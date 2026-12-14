use crate::studio::Result;
use serde::Deserialize;
use std::collections::BTreeMap;

pub const NAMES: [&str; 3] = ["night", "midnight", "dawn"];
pub const TARGETS: [&str; 10] = [
    "wt",
    "vscode",
    "iterm2",
    "terminal-app",
    "jetbrains",
    "wezterm",
    "kitty",
    "ghostty",
    "alacritty",
    "warp",
];

#[derive(Deserialize)]
pub struct Palette {
    pub background: String,
    pub foreground: String,
    pub cursor: String,
    pub selection: String,
    pub muted: String,
    pub ansi: [String; 16],
}

pub fn palette(name: &str) -> Result<Palette> {
    let mut data: BTreeMap<String, Palette> =
        serde_json::from_str(include_str!("../../themes/palettes.json"))?;
    data.remove(name)
        .ok_or_else(|| format!("Unknown theme {name}. Choose night, midnight or dawn.").into())
}

pub fn title(name: &str) -> String {
    format!("Moonlit {}{}", name[..1].to_uppercase(), &name[1..])
}

macro_rules! bundle {
    ($dir:literal,$title:literal) => {{
        macro_rules! file {
            ($path:literal) => {
                include_str!(concat!("../../terminals/", $dir, "/", $path))
            };
        }
        [
            file!("windows-terminal.json"),
            file!("vscode.json"),
            include_str!(concat!(
                "../../terminals/",
                $dir,
                "/Moonlit ",
                $title,
                ".itermcolors"
            )),
            include_str!(concat!(
                "../../terminals/",
                $dir,
                "/Moonlit ",
                $title,
                ".terminal"
            )),
            include_str!(concat!(
                "../../terminals/",
                $dir,
                "/Moonlit ",
                $title,
                ".icls"
            )),
            file!("wezterm.toml"),
            file!("kitty.conf"),
            file!("ghostty.conf"),
            file!("alacritty.toml"),
            file!("warp.yaml"),
            file!("starship.toml"),
        ]
    }};
}
pub fn asset(name: &str, target: &str) -> Result<(&'static str, &'static str)> {
    let files = match name {
        "night" => bundle!("night", "Night"),
        "midnight" => bundle!("midnight", "Midnight"),
        "dawn" => bundle!("dawn", "Dawn"),
        _ => return Err("Unknown palette".into()),
    };
    let names = [
        "windows-terminal.json",
        "vscode.json",
        "Moonlit.itermcolors",
        "Moonlit.terminal",
        "Moonlit.icls",
        "wezterm.toml",
        "kitty.conf",
        "ghostty.conf",
        "alacritty.toml",
        "warp.yaml",
        "starship.toml",
    ];
    let index = if target == "starship" {
        10
    } else {
        TARGETS
            .iter()
            .position(|&t| t == target)
            .ok_or_else(|| format!("Unknown terminal {target}"))?
    };
    Ok((names[index], files[index]))
}

pub fn preview(name: &str, ansi: bool) -> Result<()> {
    let p = palette(name)?;
    println!(
        "\n  {}    {}  /  {}",
        title(name),
        p.background,
        p.foreground
    );
    if !ansi {
        println!(
            "  ╭─  ~/Studio/frontend   main         React 19  TS   18:30\n  ╰─ ❯ git status\n  {}",
            p.ansi.join(" ")
        );
        return Ok(());
    }
    let color = |kind: u8, s: &str| {
        let [_, r, g, b] = crate::visual::rgb(s).unwrap().to_be_bytes();
        format!("\x1b[{kind};2;{r};{g};{b}m")
    };
    let fg = |s: &str| color(38, s);
    let bg = |s: &str| color(48, s);
    let line = |s: String| println!("  {}{s}  \x1b[0m", bg(&p.background));
    let a = &p.ansi;
    line(format!(
        "  {}╭─ {}  {}~/Studio/frontend {} main       {} {}React {}19  {} {}TS  {}18:30",
        fg(&p.muted),
        fg(&a[5]),
        fg(&p.cursor),
        fg(&a[5]),
        fg(&a[6]),
        fg(&p.foreground),
        fg(&p.muted),
        fg(&a[4]),
        fg(&p.foreground),
        fg(&p.muted)
    ));
    line(format!(
        "  {}╰─ {}❯ {}git {}status{} {}{}",
        fg(&p.muted),
        fg(&a[2]),
        fg(&p.foreground),
        bg(&p.selection),
        bg(&p.cursor),
        bg(&p.background),
        " ".repeat(44)
    ));
    let chips = a
        .iter()
        .map(|c| format!("{}   ", bg(c)))
        .collect::<String>();
    line(format!("     {chips}{}         ", bg(&p.background)));
    Ok(())
}

pub fn highlight(shell: &str, p: &Palette) -> String {
    let a = &p.ansi;
    match shell {
        "pwsh" => format!(
            "if (Get-Module PSReadLine) {{ Set-PSReadLineOption -Colors @{{ Command='{}'; Parameter='{}'; String='{}'; Operator='{}'; Variable='{}'; Comment='{}'; Error='{}' }} }}",
            p.cursor, a[5], a[2], a[3], a[4], p.muted, a[1]
        ),
        "fish" => format!(
            "set -g fish_color_command {}\nset -g fish_color_param {}\nset -g fish_color_quote {}\nset -g fish_color_error {}\nset -g fish_color_comment {}",
            &p.cursor[1..],
            &a[5][1..],
            &a[2][1..],
            &a[1][1..],
            &p.muted[1..]
        ),
        "zsh" => format!(
            "if typeset -p ZSH_HIGHLIGHT_STYLES >/dev/null 2>&1; then\n  ZSH_HIGHLIGHT_STYLES[command]='fg={}'\n  ZSH_HIGHLIGHT_STYLES[builtin]='fg={}'\n  ZSH_HIGHLIGHT_STYLES[unknown-token]='fg={}'\n  ZSH_HIGHLIGHT_STYLES[single-quoted-argument]='fg={}'\nfi",
            p.cursor, p.cursor, a[1], a[2]
        ),
        _ => format!(
            "if type ble-face >/dev/null 2>&1; then\n  ble-face -s command_function fg={}\n  ble-face -s command_builtin fg={}\n  ble-face -s syntax_error fg={}\nfi",
            p.cursor, p.cursor, a[1]
        ),
    }
}
