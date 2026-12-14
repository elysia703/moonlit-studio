use crate::{
    storage::{State, read_file},
    studio::{Options, Result},
    terminal, theme,
};
use std::{
    env,
    path::{Path, PathBuf},
};

pub fn profile(home: &Path, s: &str) -> PathBuf {
    let dir = if cfg!(windows) {
        // Windows Documents may be redirected to OneDrive.
        let onedrive = home.join("OneDrive/Documents/PowerShell/Microsoft.PowerShell_profile.ps1");
        let docs = home.join("Documents/PowerShell/Microsoft.PowerShell_profile.ps1");
        if onedrive.exists() && !docs.exists() {
            onedrive
        } else {
            docs
        }
    } else {
        home.join(".config/powershell/Microsoft.PowerShell_profile.ps1")
    };
    match s {
        "pwsh" => dir,
        "bash" => home.join(".bashrc"),
        "zsh" => home.join(".zshrc"),
        _ => home.join(".config/fish/config.fish"),
    }
}
pub fn settings(home: &Path, t: &str) -> PathBuf {
    match t{
        "wt"=>home.join("AppData/Local/Packages/Microsoft.WindowsTerminal_8wekyb3d8bbwe/LocalState/settings.json"),
        _ if cfg!(windows)=>home.join("AppData/Roaming/Code/User/settings.json"),
        _ if cfg!(target_os="macos")=>home.join("Library/Application Support/Code/User/settings.json"),
        _=>home.join(".config/Code/User/settings.json")
    }
}

fn layout(source: &str, compact: bool, projects: bool) -> String {
    let mut section = "";
    let mut result = String::new();
    for line in source.lines() {
        if line.starts_with('[') && line.ends_with(']') {
            section = line;
        }
        let mut row = line.to_string();
        if line.starts_with("[╭─]") {
            row = if compact {
                line.split("$fill").next().unwrap().into()
            } else {
                line.replace("$cmd_duration$time", "")
            };
        } else if !compact
            && projects
            && matches!(section, "[nodejs]" | "[custom.typescript]")
            && line.starts_with("format = ")
            && line.contains("Node $")
        {
            row = format!("{}\"", line.split("( [·").next().unwrap());
        } else if line.starts_with("truncation_length = ") {
            let n = match section {
                "[directory]" => {
                    if compact {
                        1
                    } else {
                        2
                    }
                }
                "[git_branch]" => {
                    if compact {
                        10
                    } else {
                        16
                    }
                }
                _ => 0,
            };
            if n > 0 {
                row = format!("truncation_length = {n}");
            }
        }
        result.push_str(&row);
        result.push('\n');
    }
    result
}

fn shell_profile(
    original: &str,
    shell: &str,
    options: &Options,
    p: &theme::Palette,
) -> Result<String> {
    let (init, hook) = match shell {
        "pwsh" => (
            "Invoke-Expression (&starship init powershell)",
            r#". "$HOME/.config/moonlit/width.ps1""#,
        ),
        "fish" => (
            "starship init fish | source",
            r#"source "$HOME/.config/moonlit/width.fish""#,
        ),
        "zsh" => (
            r#"eval "$(starship init zsh)""#,
            r#". "$HOME/.config/moonlit/width.sh""#,
        ),
        "bash" => (
            r#"eval "$(starship init bash)""#,
            r#". "$HOME/.config/moonlit/width.sh""#,
        ),
        _ => return Err("Unsupported shell".into()),
    };
    // A v3 profile may already source the exact documented hook. Disable
    // just that line on request; preserve the original in the snapshot.
    let cleaned;
    let original = if !options.adaptive {
        cleaned = original
            .split_inclusive('\n')
            .filter(|line| line.trim() != hook)
            .collect::<String>();
        &cleaned
    } else {
        original
    };
    let active = |pattern: &str| {
        original
            .lines()
            .any(|l| !l.trim_start().starts_with('#') && l.contains(pattern))
    };
    if original.contains("# >>> Moonlit Studio") {
        return Err("Found an existing unmanaged Moonlit block. Restore its state first.".into());
    }
    let mut lines = vec![];
    if !active("starship init ") {
        lines.push(init.to_owned());
    }
    let width = active("moonlit/width.");
    if width && !options.adaptive {
        return Err(
            "Existing width hook found. Keep adaptive mode or remove the old hook first.".into(),
        );
    }
    if options.adaptive && !width {
        lines.push(hook.into());
    }
    if options.highlight {
        lines.push(theme::highlight(shell, p));
    }
    if lines.is_empty() {
        return Ok(original.into());
    }
    let body = if shell == "fish" {
        format!("if status is-interactive\n{}\nend", lines.join("\n"))
    } else {
        lines.join("\n")
    };
    let block = format!("\n# >>> Moonlit Studio >>>\n{body}\n# <<< Moonlit Studio <<<\n");
    Ok(original.to_owned()
        + &if original.contains("\r\n") {
            block.replace('\n', "\r\n")
        } else {
            block
        })
}

fn track(
    state: &mut State,
    path: PathBuf,
    render: impl FnOnce(&str) -> Result<String>,
) -> Result<()> {
    if state.active.contains_key(&path) {
        return Err(format!("Duplicate target: {}", path.display()).into());
    }
    let old = match state.original.get(&path) {
        Some(v) => v.clone(),
        None => read_file(&path)?,
    };
    let content = render(old.as_deref().unwrap_or(""))?;
    state.original.insert(path.clone(), old);
    state.active.insert(path, Some(content));
    Ok(())
}

pub fn plan(home: &Path, old: &State, opt: Options) -> Result<State> {
    let p = theme::palette(&opt.theme)?;
    let mut next = old.clone();
    next.active.clear();
    let root = home.join(".config");
    let data = root.join("moonlit");
    let mut wide = theme::asset(&opt.theme, "starship")?.1.to_owned();
    if opt.projects {
        let path = env::current_exe()?;
        let exe = path
            .to_str()
            .ok_or("CLI path is not UTF-8")?
            .replace('\\', "/");
        let exe = exe.strip_prefix("//?/").unwrap_or(&exe);
        wide = wide
            .replace(
                "[custom.moonlit]\ndisabled = true",
                "[custom.moonlit]\ndisabled = false",
            )
            .replace(
                "[\"moonlit\", \"prompt\"",
                &format!("[{}, \"prompt\"", serde_json::to_string(exe)?),
            );
        if wide.contains("[custom.moonlit]\ndisabled = true") {
            return Err("Could not enable project badge".into());
        }
    }
    track(&mut next, root.join("starship.toml"), |_| Ok(wide.clone()))?;
    if opt.adaptive {
        for (name, small) in [("medium", false), ("compact", true)] {
            track(&mut next, data.join(format!("{name}.toml")), |_| {
                Ok(layout(&wide, small, opt.projects))
            })?;
        }
        for (file, body) in [
            ("width.ps1", include_str!("../../adaptive/width.ps1")),
            ("width.sh", include_str!("../../adaptive/width.sh")),
            ("width.fish", include_str!("../../adaptive/width.fish")),
        ] {
            track(&mut next, data.join(file), |_| {
                Ok(body.replace("\r\n", "\n"))
            })?;
        }
    }
    for (shell, path) in &opt.profiles {
        track(&mut next, path.clone(), |s| {
            shell_profile(s, shell, &opt, &p)
        })?;
    }
    for (target, path) in &opt.targets {
        let (filename, value) = theme::asset(&opt.theme, target)?;
        if let Some(settings) = path {
            if !settings.is_file() {
                return Err(format!(
                    "Settings not found: {}. Open the app first or pass --settings PATH.",
                    settings.display()
                )
                .into());
            }
            track(&mut next, settings.clone(), |text| {
                terminal::merge(target, text, &opt.theme)
            })?;
        } else {
            track(&mut next, data.join("active").join(filename), |_| {
                Ok(value.to_string())
            })?;
        }
    }
    next.original.retain(|k, _| next.active.contains_key(k));
    next.options = Some(opt);
    Ok(next)
}
