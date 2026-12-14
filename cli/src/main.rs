mod detect;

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

fn detect_project(dir: &Path, cache: Option<&Path>) -> (String, &'static str) {
    let mut stamps = vec![];
    for &name in detect::FILES {
        if let Ok(m) = dir.join(name).symlink_metadata()
            && m.is_file()
            && m.len() <= 1024 * 1024
        {
            stamps.push((name, m.len(), m.modified().ok()));
        }
    }
    if stamps.is_empty() {
        return (String::new(), "no manifest");
    }
    let stamp = key((env!("CARGO_PKG_VERSION"), &stamps));
    let path = cache.map(|p| p.join(format!("{:016x}.json", key(dir))));
    if let Some(p) = &path
        && let Some(s) = read(p, 256)
        && let Ok((saved, label)) = serde_json::from_str::<(u64, String)>(&s)
        && stamp == saved
        && label
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, ' ' | '.'))
    {
        return (label, "hit");
    }
    let mut files = BTreeMap::new();
    for (name, _, _) in &stamps {
        if let Some(text) = read(&dir.join(name), 1024 * 1024) {
            files.insert(*name, text);
        }
    }
    let label = detect::identify(&files);
    if files.len() == stamps.len()
        && let Some(p) = path
        && let Ok(value) = serde_json::to_string(&(stamp, &label))
        && save(&p, &value).is_ok()
    {
        return (label, "miss");
    }
    (label, "uncached")
}

fn icon(label: &str) -> &str {
    match label.split_whitespace().next().unwrap_or("") {
        "React" => "",
        "Vue" => "",
        "Next.js" => "",
        "Nuxt" => "",
        "Angular" => "",
        "Svelte" => "",
        "Spring" => "",
        "Maven" => "",
        "Gradle" => "",
        "Django" => "",
        "FastAPI" => "",
        "Flask" => "",
        "Flutter" => "",
        "Electron" => "",
        "Tauri" => "",
        _ => "",
    }
}

fn main() {
    let mut args = env::args().skip(1);
    let command = args.next();
    match command.as_deref() {
        Some("--version") => println!("moonlit {}", env!("CARGO_PKG_VERSION")),
        Some("--help" | "-h") => {
            println!("moonlit detect [--verbose]  Print one project badge for this directory")
        }
        None | Some("detect" | "prompt") => {
            let Ok(dir) = env::current_dir() else {
                return;
            };
            let (label, state) = detect_project(&dir, cache_dir().as_deref());
            if args.next().as_deref() == Some("--verbose") {
                eprintln!("cache: {state}");
            }
            if !label.is_empty() {
                if command.as_deref() == Some("prompt") {
                    print!("{} ", icon(&label));
                }
                println!("{label}");
            }
        }
        _ => {
            eprintln!("Usage: moonlit detect [--verbose]");
            std::process::exit(2);
        }
    }
}

#[cfg(test)]
mod tests;
