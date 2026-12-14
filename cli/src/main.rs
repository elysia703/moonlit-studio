mod detect;
mod inputs;
mod rules;
mod setup;
mod storage;
mod studio;
mod terminal;
mod theme;
mod visual;

use std::{
    collections::BTreeMap,
    env, fs,
    hash::{DefaultHasher, Hash, Hasher},
    io::{self, Read, Write},
    path::{Path, PathBuf},
};

fn key(value: impl Hash) -> u64 {
    let mut h = DefaultHasher::new();
    value.hash(&mut h);
    h.finish()
}

fn cache_dir() -> Option<PathBuf> {
    let base = env::var_os(if cfg!(windows) {
        "LOCALAPPDATA"
    } else {
        "XDG_CACHE_HOME"
    })
    .map(PathBuf::from)
    .filter(|p| p.is_absolute())
    .or_else(|| env::home_dir().map(|p| p.join(".cache")))?;
    Some(base.join("moonlit"))
}

fn read(path: &Path, limit: u64) -> Option<String> {
    let mut s = String::new();
    fs::File::open(path)
        .ok()?
        .take(limit + 1)
        .read_to_string(&mut s)
        .ok()?;
    (s.len() as u64 <= limit).then_some(s)
}

fn save(path: &Path, value: &str) -> io::Result<()> {
    fs::create_dir_all(path.parent().unwrap())?;
    let temp = path.with_extension(format!("{}.tmp", std::process::id()));
    let mut f = fs::File::create_new(&temp)?;
    let result = f.write_all(value.as_bytes());
    drop(f);
    if let Err(e) = result.and_then(|()| fs::rename(&temp, path)) {
        let _ = fs::remove_file(temp);
        return Err(e);
    }
    Ok(())
}

fn detect_project(
    dir: &Path,
    cache: Option<&Path>,
    rules: &rules::Rules,
    rules_key: u64,
) -> (String, &'static str, Option<usize>) {
    let stamps = inputs::snapshot(dir, rules);
    if stamps.is_empty() {
        return (String::new(), "no manifest", None);
    }
    let stamp = key((env!("CARGO_PKG_VERSION"), rules_key, &stamps));
    let path = cache.map(|p| p.join(format!("{:016x}.json", key(dir))));
    if let Some(p) = &path
        && let Some(s) = read(p, 256)
        && let Ok((saved, label, index)) = serde_json::from_str::<(u64, String, Option<usize>)>(&s)
        && stamp == saved
        && (label.is_empty() || rules::safe_name(&label))
    {
        return (label, "hit", index);
    }
    let mut files = BTreeMap::new();
    for (name, _, _) in &stamps {
        if let Some(text) = read(&dir.join(name), inputs::LIMIT) {
            files.insert(name.as_str(), text);
        }
    }
    let (label, index) = rules.choose(&files, detect::identify(&files));
    if files.len() == stamps.len()
        && let Some(p) = path
        && let Ok(value) = serde_json::to_string(&(stamp, &label, index))
        && save(&p, &value).is_ok()
    {
        return (label, "miss", index);
    }
    (label, "uncached", index)
}

fn main() {
    let mut args = env::args().skip(1);
    let command = args.next();
    match command.as_deref() {
        Some("--version") => println!("moonlit {}", env!("CARGO_PKG_VERSION")),
        None | Some("detect" | "prompt" | "check") => {
            let Ok(dir) = env::current_dir() else {
                return;
            };
            let check = command.as_deref() == Some("check");
            let flags: Vec<_> = args.collect();
            let verbose = flags.iter().any(|v| v == "--verbose");
            let palette = flags
                .windows(2)
                .find(|v| v[0] == "--theme")
                .map(|v| v[1].as_str())
                .unwrap_or("night");
            let ansi = flags.iter().any(|v| v == "--color") && env::var_os("NO_COLOR").is_none();
            let path = rules::path();
            let text = match path.as_deref() {
                Some(p) if p.exists() => read(p, 65536),
                _ => Some(String::new()),
            };
            let parsed = text
                .as_deref()
                .ok_or_else(|| "Cannot read rules (expected UTF-8, max 64 KiB)".to_string())
                .and_then(rules::Rules::parse);
            let rules = match parsed {
                Ok(r) => r,
                Err(e) => {
                    if check || verbose {
                        eprintln!("{e}");
                    }
                    if check {
                        std::process::exit(1);
                    }
                    rules::Rules::default()
                }
            };
            if check {
                println!(
                    "{} custom rules: {}",
                    rules.rule.len(),
                    path.unwrap_or_default().display()
                );
                return;
            }
            let (label, state, index) =
                detect_project(&dir, cache_dir().as_deref(), &rules, key(text));
            if verbose {
                eprintln!("cache: {state}");
            }
            if !label.is_empty() {
                if command.as_deref() == Some("prompt") {
                    println!("{}", visual::render(&label, &rules, index, ansi, palette));
                } else {
                    println!("{label}");
                }
            }
        }
        Some(cmd) => {
            if let Err(e) = studio::run(cmd, args.collect()) {
                eprintln!("moonlit: {e}");
                std::process::exit(1);
            }
        }
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod coverage;
