use crate::{setup, storage, theme};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    env, fs,
    io::{self, IsTerminal, Write},
    path::{Path, PathBuf},
};

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
#[derive(Serialize, Deserialize, Clone, PartialEq)]
pub struct Options {
    pub theme: String,
    pub projects: bool,
    pub adaptive: bool,
    pub highlight: bool,
    pub profiles: BTreeMap<String, PathBuf>,
    pub targets: BTreeMap<String, Option<PathBuf>>,
}
impl Default for Options {
    fn default() -> Self {
        Self {
            theme: "night".into(),
            projects: true,
            adaptive: true,
            highlight: false,
            profiles: BTreeMap::new(),
            targets: BTreeMap::new(),
        }
    }
}

pub const HELP: &str = "Moonlit Studio 4.0  ·  Terminal themes and project awareness

  moonlit preview [night|midnight|dawn] [--color]
  moonlit doctor                         Inspect this environment
  moonlit install                        Interactive setup
  moonlit config                         Show active paths and choices
  moonlit config projects|adaptive|highlight on|off
  moonlit theme <night|midnight|dawn>    Switch installed components
  moonlit update                         Refresh assets from this CLI
  moonlit restore                        Undo the last install or switch
  moonlit uninstall                      Return to the pre-install configuration
  moonlit export <new-directory>         Write all three themes for ten terminals
  moonlit check                          Validate user rules
  moonlit detect [--verbose]             Identify the current project
  moonlit prompt [--color]               Print the project badge

Install options:
  --theme NAME  --shell pwsh,bash,zsh,fish|none  --profile PATH (one shell)
  --terminal wt,vscode,kitty,...|none   --settings PATH (one of wt or vscode)
  --no-projects   --no-adaptive   --highlight
  --dry-run       --yes     --home ABSOLUTE-SANDBOX-DIRECTORY
Native import targets: iterm2, terminal-app, jetbrains, wezterm, ghostty, kitty, alacritty, warp.
Only explicit wt/vscode targets merge live settings. Other targets write import files.";

fn ask(label: &str, default: &str) -> Result<String> {
    print!("{label} [{default}]  ");
    io::stdout().flush()?;
    let mut s = String::new();
    if io::stdin().read_line(&mut s)? == 0 {
        return Err("Cancelled: input closed".into());
    }
    match s.trim() {
        "" => Ok(default.into()),
        "q" | "quit" => Err("Cancelled".into()),
        s => Ok(s.into()),
    }
}
pub fn confirm(label: &str, default: bool) -> Result<bool> {
    let s = ask(label, if default { "Y/n" } else { "y/N" })?;
    match s.to_lowercase().as_str() {
        "y" | "yes" => Ok(true),
        "n" | "no" => Ok(false),
        "y/n" => Ok(default),
        _ => Err("Expected yes or no".into()),
    }
}

fn detected() -> (&'static str, &'static str) {
    let shell = env::var("STARSHIP_SHELL")
        .or_else(|_| env::var("SHELL"))
        .unwrap_or_default();
    let s = if shell.ends_with("fish") {
        "fish"
    } else if shell.ends_with("zsh") {
        "zsh"
    } else if shell.ends_with("bash") {
        "bash"
    } else if cfg!(windows) || shell.ends_with("pwsh") {
        "pwsh"
    } else {
        "bash"
    };
    let term = env::var("TERM_PROGRAM").unwrap_or_default();
    let t = match term.as_str() {
        "vscode" => "vscode",
        "WezTerm" => "wezterm",
        "iTerm.app" => "iterm2",
        "Apple_Terminal" => "terminal-app",
        "ghostty" => "ghostty",
        "WarpTerminal" => "warp",
        _ if env::var_os("WT_SESSION").is_some() => "wt",
        _ if env::var_os("KITTY_WINDOW_ID").is_some() => "kitty",
        _ => "none",
    };
    (s, t)
}
fn which(name: &str) -> Option<PathBuf> {
    env::split_paths(&env::var_os("PATH")?)
        .filter(|p| p.is_absolute())
        .map(|p| p.join(format!("{name}{}", env::consts::EXE_SUFFIX)))
        .find(|p| p.is_file())
}

fn doctor(home: &Path, state: &storage::State) -> Result<()> {
    let (s, t) = detected();
    println!(
        "Moonlit {} · {} / {}\nShell hint: {s}  Terminal hint: {t}",
        env!("CARGO_PKG_VERSION"),
        env::consts::OS,
        env::consts::ARCH
    );
    for app in ["starship", "pwsh", "bash", "zsh", "fish", "node"] {
        println!(
            "  {app:10} {}",
            which(app)
                .map(|p| p.display().to_string())
                .unwrap_or("not on PATH".into())
        );
    }
    #[cfg(windows)]
    if let Some(git_bash) = env::var_os("ProgramFiles")
        .map(|p| PathBuf::from(p).join("Git/bin/bash.exe"))
        .filter(|p| p.is_file())
    {
        println!("  Git Bash   {}", git_bash.display());
    }
    println!("  Font       Select a Nerd Font Mono in the terminal profile.");
    if let Some(p) = env::var_os("STARSHIP_CONFIG") {
        println!("  STARSHIP_CONFIG={}", PathBuf::from(p).display());
    }
    if let Some(opt) = &state.options {
        describe(opt);
        storage::verify(&state.active)?;
        println!("Managed files match their last applied versions.");
    } else {
        println!(
            "No managed installation. Existing Starship: {}",
            home.join(".config/starship.toml").is_file()
        );
    }
    let path = env::var_os("MOONLIT_RULES")
        .map(PathBuf::from)
        .unwrap_or_else(|| home.join(".config/moonlit/rules.toml"));
    if let Some(text) = storage::read_file(&path)? {
        crate::rules::Rules::parse(&text)?;
        println!("Rules OK: {}", path.display());
    }
    if which("starship").is_none() {
        return Err("Install Starship first: https://starship.rs".into());
    }
    Ok(())
}
fn describe(opt: &Options) {
    println!(
        "{} · projects {} · adaptive {} · syntax {}",
        theme::title(&opt.theme),
        opt.projects,
        opt.adaptive,
        opt.highlight
    );
    for (s, path) in &opt.profiles {
        println!("  {s}: {}", path.display());
    }
    for (t, path) in &opt.targets {
        println!(
            "  {t}: {}",
            path.as_ref()
                .map(|p| p.display().to_string())
                .unwrap_or("native import".into())
        );
    }
}

fn selection(value: &str, allowed: &[&str]) -> Result<Vec<String>> {
    if value == "none" {
        return Ok(vec![]);
    }
    let mut out = vec![];
    for item in value.split(',').map(str::trim) {
        if !allowed.contains(&item) {
            return Err(format!(
                "Unsupported selection {item}. Choose {} or none",
                allowed.join(", ")
            )
            .into());
        }
        if !out.iter().any(|s| s == item) {
            out.push(item.to_owned());
        }
    }
    Ok(out)
}

fn export(dir: &Path, dry: bool) -> Result<()> {
    if dir.try_exists()? {
        return Err("Choose a new directory; export never overwrites files".into());
    }
    if !dry {
        fs::create_dir(dir)?;
        for name in theme::NAMES {
            let sub = dir.join(name);
            fs::create_dir(&sub)?;
            for target in theme::TARGETS.into_iter().chain(["starship"]) {
                let (file, text) = theme::asset(name, target)?;
                fs::File::create_new(sub.join(file))?.write_all(text.as_bytes())?;
            }
        }
    }
    println!(
        "{}: three palettes, ten terminal formats and Starship in {}",
        if dry { "Dry run" } else { "Exported" },
        dir.display()
    );
    Ok(())
}
fn custom_path(home: &Path, value: &str, sandbox: bool) -> Result<PathBuf> {
    let path = PathBuf::from(value);
    if !path.is_absolute()
        || path
            .components()
            .any(|c| c == std::path::Component::ParentDir)
        || (sandbox && !path.starts_with(home))
    {
        return Err("Use an absolute path without .. inside the selected home".into());
    }
    Ok(path)
}

pub fn run(command: &str, args: Vec<String>) -> Result<()> {
    if matches!(command, "--help" | "-h" | "help") || args.iter().any(|a| a == "--help") {
        println!("{HELP}");
        return Ok(());
    }
    let mut opt = Options::default();
    let (mut dry, mut yes, mut color) = (false, false, false);
    let (mut home_arg, mut shells, mut terms, mut profile, mut settings, mut arg) =
        (None, None, None, None, None, None);
    let mut wizard = command == "install" && args.is_empty();
    let mut toggle = None;
    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        let mut value = || {
            it.next()
                .filter(|s| !s.starts_with("--"))
                .ok_or_else(|| format!("Missing value for {a}"))
        };
        match a.as_str() {
            "--home" => home_arg = Some(value()?),
            "--interactive" if command == "install" => wizard = true,
            "projects" | "adaptive" | "highlight" if command == "config" && toggle.is_none() => {
                let enabled = match value()?.as_str() {
                    "on" => true,
                    "off" => false,
                    _ => return Err("Expected on or off".into()),
                };
                toggle = Some((a, enabled));
            }
            "--dry-run" => dry = true,
            "--yes" => yes = true,
            "--color" if command == "preview" => color = true,
            "--theme" if command == "install" => opt.theme = value()?,
            "--shell" if command == "install" => shells = Some(value()?),
            "--terminal" if command == "install" => terms = Some(value()?),
            "--profile" if command == "install" => profile = Some(value()?),
            "--settings" if command == "install" => settings = Some(value()?),
            "--no-projects" if command == "install" => opt.projects = false,
            "--no-adaptive" if command == "install" => opt.adaptive = false,
            "--highlight" if command == "install" => opt.highlight = true,
            _ if !a.starts_with('-')
                && arg.is_none()
                && matches!(command, "theme" | "preview" | "export") =>
            {
                arg = Some(a)
            }
            _ => return Err(format!("Unexpected argument {a}. See moonlit --help.").into()),
        }
    }
    let ansi = color || (io::stdout().is_terminal() && env::var_os("NO_COLOR").is_none());
    if command == "preview" {
        if let Some(n) = arg {
            theme::preview(&n, ansi)?;
        } else {
            for n in theme::NAMES {
                theme::preview(n, ansi)?;
            }
        }
        return Ok(());
    }
    if command == "export" {
        return export(
            Path::new(&arg.ok_or("Specify a new output directory")?),
            dry,
        );
    }
    let sandbox = home_arg.is_some();
    let home = home_arg
        .map(PathBuf::from)
        .or_else(env::home_dir)
        .ok_or("Cannot find home")?;
    if !home.is_absolute() {
        return Err("Expected absolute home path".into());
    }
    let dir = home.join(".config/moonlit/v4");
    let current = storage::load(&dir, None)?;
    let installed = || {
        current
            .options
            .clone()
            .ok_or("No managed installation. Run moonlit install first.")
    };
    let next = match command {
        "doctor" => return doctor(&home, &current),
        "config" if toggle.is_some() => {
            let (key, on) = toggle.unwrap();
            let mut opt = installed()?;
            match key.as_str() {
                "projects" => opt.projects = on,
                "adaptive" => opt.adaptive = on,
                _ => opt.highlight = on,
            }
            describe(&opt);
            setup::plan(&home, &current, opt)?
        }
        "config" => {
            println!(
                "Config: {}\nRules: {}\nBackups: {}",
                home.join(".config/starship.toml").display(),
                home.join(".config/moonlit/rules.toml").display(),
                dir.display()
            );
            if let Some(o) = &current.options {
                describe(o);
            } else {
                println!("Not managed by v4.");
            }
            return Ok(());
        }
        "install" => {
            if wizard {
                let (s, t) = detected();
                println!(
                    "Moonlit Studio 4.0    {} / {s} / {t}    q cancels",
                    env::consts::OS
                );
                for n in theme::NAMES {
                    theme::preview(n, ansi)?;
                }
                opt.theme = ask("Palette", "night")?;
                shells = Some(ask(
                    "Shells: pwsh, bash, zsh, fish (comma list or none)",
                    s,
                )?);
                println!(
                    "Terminal targets: {}. wt/vscode edit live colors, others create imports.",
                    theme::TARGETS.join(", ")
                );
                terms = Some(ask("Terminal targets", "none")?);
                opt.adaptive = confirm("Adaptive layout?", true)?;
                opt.projects = confirm("Project badges?", true)?;
                opt.highlight = confirm("Syntax highlighting (Bash/Zsh require a plugin)?", false)?;
            }
            if !dry && !sandbox && which("starship").is_none() {
                return Err("Starship is required. Run moonlit doctor.".into());
            }
            let sh = selection(
                shells.as_deref().unwrap_or("none"),
                &["pwsh", "bash", "zsh", "fish"],
            )?;
            if profile.is_some() && sh.len() != 1 {
                return Err("--profile needs one shell".into());
            }
            for s in sh {
                let path = match &profile {
                    Some(p) => custom_path(&home, p, sandbox)?,
                    None => setup::profile(&home, &s),
                };
                opt.profiles.insert(s, path);
            }
            let targets = selection(terms.as_deref().unwrap_or("none"), &theme::TARGETS)?;
            if settings.is_some()
                && (targets.len() != 1 || !matches!(targets[0].as_str(), "wt" | "vscode"))
            {
                return Err("--settings needs exactly one wt or vscode target".into());
            }
            for t in targets {
                let path = if matches!(t.as_str(), "wt" | "vscode") {
                    Some(match &settings {
                        Some(p) => custom_path(&home, p, sandbox)?,
                        None => setup::settings(&home, &t),
                    })
                } else {
                    None
                };
                opt.targets.insert(t, path);
            }
            theme::palette(&opt.theme)?;
            describe(&opt);
            setup::plan(&home, &current, opt)?
        }
        "theme" | "update" => {
            let mut opt = installed()?;
            if command == "theme" {
                opt.theme = match arg {
                    Some(v) => v,
                    None => ask("Palette: night, midnight or dawn", &opt.theme)?,
                };
            }
            theme::palette(&opt.theme)?;
            describe(&opt);
            setup::plan(&home, &current, opt)?
        }
        "restore" => {
            installed()?;
            let mut snapshot = storage::load(
                &dir,
                Some(current.previous.ok_or("No previous installation")?),
            )?;
            // Newly adopted files are in the backup for recovery only. Restore
            // their original contents without continuing to monitor them.
            snapshot
                .original
                .retain(|p, _| snapshot.active.contains_key(p));
            snapshot
        }
        "uninstall" => {
            installed()?;
            storage::State::default()
        }
        _ => return Err(format!("Unknown command {command}. See moonlit --help.").into()),
    };
    if next
        .options
        .as_ref()
        .is_some_and(|o| o.targets.values().any(Option::is_none))
    {
        println!(
            "Import or link the selected files from {}",
            home.join(".config/moonlit/active").display()
        );
    }
    storage::commit(&dir, &current, next, dry, yes)
}
