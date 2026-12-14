use regex::Regex;
use serde_json::Value;
use std::collections::BTreeMap;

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
];

type Files<'a> = BTreeMap<&'a str, String>;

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

fn web(text: &str) -> Option<String> {
    let json: Value = serde_json::from_str(text).ok()?;
    for (key, name) in [
        ("@tauri-apps/api", "Tauri"),
        ("@tauri-apps/cli", "Tauri"),
        ("electron", "Electron"),
        ("next", "Next.js"),
        ("nuxt", "Nuxt"),
        ("@angular/core", "Angular"),
        ("svelte", "Svelte"),
        ("vue", "Vue"),
        ("react", "React"),
    ] {
        for section in [
            "dependencies",
            "devDependencies",
            "optionalDependencies",
            "peerDependencies",
        ] {
            if let Some(v) = json
                .get(section)
                .and_then(|d| d.get(key))
                .and_then(Value::as_str)
            {
                return Some(label(name, v, 1));
            }
        }
    }
    None
}

fn maven(text: &str) -> Option<String> {
    let doc = roxmltree::Document::parse(text).ok()?;
    let root = doc.root_element();
    if !root.has_tag_name("project") {
        return None;
    }
    let mut found = false;
    for node in root
        .descendants()
        .filter(|n| matches!(n.tag_name().name(), "parent" | "dependency" | "plugin"))
    {
        let child = |key: &str| {
            node.children()
                .find(|n| n.has_tag_name(key))
                .and_then(|n| n.text())
                .unwrap_or("")
                .trim()
        };
        if child("groupId") != "org.springframework.boot"
            || !child("artifactId").starts_with("spring-boot")
        {
            continue;
        }
        found = true;
        let mut ver = child("version");
        if let Some(key) = ver.strip_prefix("${").and_then(|s| s.strip_suffix('}')) {
            ver = root
                .children()
                .find(|n| n.has_tag_name("properties"))
                .and_then(|p| p.children().find(|n| n.has_tag_name(key)))
                .and_then(|n| n.text())
                .unwrap_or("");
        }
        if !ver.is_empty() {
            return Some(label("Spring Boot", ver, 2));
        }
    }
    Some(if found { "Spring Boot" } else { "Maven" }.into())
}

fn gradle(text: &str) -> String {
    let comments = Regex::new(r"(?s)/\*.*?\*/|//[^\n]*").unwrap();
    let clean = comments.replace_all(text, "");
    let plugin = Regex::new(r#"(?-u)\bid\s*\(?\s*["']org\.springframework\.boot["']\s*\)?(?:\s*version\s*\(?\s*["']([0-9.]+))?"#).unwrap();
    if let Some(c) = plugin.captures(&clean) {
        return label("Spring Boot", c.get(1).map_or("", |m| m.as_str()), 2);
    }
    if clean.contains("org.springframework.boot:spring-boot-") {
        "Spring Boot"
    } else {
        "Gradle"
    }
    .into()
}

fn python(files: &Files) -> Option<String> {
    let mut deps = Vec::new();
    if let Some(req) = files.get("requirements.txt") {
        deps.extend(req.lines().map(str::to_owned));
    }
    if let Some(t) = files
        .get("pyproject.toml")
        .and_then(|s| toml::from_str::<toml::Value>(s).ok())
    {
        if let Some(list) = t
            .get("project")
            .and_then(|p| p.get("dependencies"))
            .and_then(|v| v.as_array())
        {
            deps.extend(list.iter().filter_map(|v| v.as_str()).map(str::to_owned));
        }
        if let Some(map) = t
            .get("tool")
            .and_then(|v| v.get("poetry"))
            .and_then(|p| p.get("dependencies"))
            .and_then(|v| v.as_table())
        {
            deps.extend(
                map.iter()
                    .map(|(k, v)| format!("{k} {}", v.as_str().unwrap_or(""))),
            );
        }
    }
    for name in ["Django", "FastAPI", "Flask"] {
        for line in &deps {
            let line = line.trim();
            let end = line
                .find(|c: char| !c.is_ascii_alphanumeric() && !matches!(c, '-' | '_' | '.'))
                .unwrap_or(line.len());
            if line[..end].eq_ignore_ascii_case(name) {
                let rest = &line[end..];
                let version = if rest.starts_with('[') {
                    rest.split_once(']').map_or("", |(_, v)| v)
                } else {
                    rest
                };
                return Some(label(name, version, 2));
            }
        }
    }
    None
}

pub fn identify(files: &Files) -> String {
    if files.contains_key("tauri.conf.json") {
        return "Tauri".into();
    }
    if let Some(text) = files
        .get("Cargo.toml")
        .and_then(|s| toml::from_str::<toml::Value>(s).ok())
    {
        if text
            .get("dependencies")
            .and_then(|v| v.get("tauri"))
            .is_some()
        {
            return "Tauri".into();
        }
    }
    for file in ["pubspec.yaml", "pubspec.yml"] {
        if let Some(s) = files.get(file) {
            if s.lines().any(|l| {
                l.split('#')
                    .next()
                    .unwrap_or("")
                    .trim()
                    .starts_with("flutter:")
            }) {
                return "Flutter".into();
            }
        }
    }
    if let Some(app) = files.get("package.json").and_then(|s| web(s)) {
        return app;
    }
    let mut tool = None;
    if let Some(s) = files.get("pom.xml").and_then(|s| maven(s)) {
        if s != "Maven" {
            return s;
        }
        tool = Some(s);
    }
    for file in ["build.gradle.kts", "build.gradle"] {
        if let Some(text) = files.get(file) {
            let s = gradle(text);
            if s != "Gradle" {
                return s;
            }
            tool.get_or_insert(s);
        }
    }
    python(files).or(tool).unwrap_or_else(|| {
        if files.contains_key("Cargo.toml") {
            "Cargo"
        } else {
            ""
        }
        .into()
    })
}
