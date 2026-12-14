mod apple;
mod jvm;
mod native;
mod python;
mod web;
use jvm::{gradle, maven};
use python::python;
use std::collections::BTreeMap;
use web::web;

pub const FILES: &[&str] = &[
    "package.json",
    "pom.xml",
    "build.gradle",
    "build.gradle.kts",
    "requirements.txt",
    "pyproject.toml",
    "Cargo.toml",
    "pubspec.yaml",
    "pubspec.yml",
    "tauri.conf.json",
    "composer.json",
    "Gemfile",
    "go.mod",
    "Package.swift",
    "CMakeLists.txt",
    "project.godot",
    "project.config.json",
    "module.json5",
    "oh-package.json5",
    ".moonlit",
];

pub(crate) type Files<'a> = BTreeMap<&'a str, String>;

// Only display a declared numeric prefix. Never copy arbitrary manifest text into a prompt.
fn label(name: &str, raw: &str, precision: usize) -> String {
    let raw = raw.trim().trim_start_matches(['^', '~', '=', ' ', 'v']);
    let raw = raw.strip_prefix(">=").unwrap_or(raw).trim_start();
    if raw.contains("||") {
        return name.into();
    }
    let digits: String = raw
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    let version = digits
        .split('.')
        .take(precision)
        .take_while(|s| !s.is_empty() && s.len() <= 4)
        .collect::<Vec<_>>()
        .join(".");
    if version.is_empty() {
        name.into()
    } else {
        format!("{name} {version}")
    }
}

pub fn identify(files: &Files) -> String {
    let mut best = (0, String::new());
    let mut offer = |candidate: Option<String>| {
        if let Some(name) = candidate {
            let rank = priority(&name);
            if rank > best.0 {
                best = (rank, name);
            }
        }
    };
    offer(apple::detect(files));
    offer(native::detect(files));
    offer(files.get("package.json").and_then(|s| web(s)));
    offer(files.get("pom.xml").and_then(|s| maven(s)));
    for file in ["build.gradle.kts", "build.gradle"] {
        offer(files.get(file).map(|s| gradle(s)));
    }
    offer(python(files));
    best.1
}

pub fn priority(name: &str) -> u8 {
    match name.split_whitespace().next().unwrap_or("") {
        "" => 0,
        "Maven" | "Gradle" | "Cargo" => 10,
        "MyBatis-Plus" | "PyTorch" | "TensorFlow" => 30,
        "Tauri" | "Flutter" | "Expo" | "Electron" | "SwiftUI" | "Unity" | "Godot" | "Unreal" => 80,
        _ => 60,
    }
}
