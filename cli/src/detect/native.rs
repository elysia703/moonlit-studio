use super::{Files, label};
use serde_json::Value;

fn cargo(text: &str) -> Option<String> {
    let project = toml::from_str::<toml::Value>(text).ok()?;
    let deps = project.get("dependencies")?.as_table()?;
    for (key, name) in [
        ("tauri", "Tauri"),
        ("bevy", "Bevy"),
        ("axum", "Axum"),
        ("actix-web", "Actix Web"),
        ("rocket", "Rocket"),
    ] {
        if let Some(dep) = deps.get(key) {
            if key == "tauri" {
                return Some(name.into());
            }
            let v = dep
                .as_str()
                .or_else(|| dep.get("version")?.as_str())
                .unwrap_or("");
            return Some(label(name, v, 2));
        }
    }
    None
}

fn go(text: &str) -> Option<String> {
    for line in text.lines() {
        let line = line.split("//").next()?.trim();
        let mut parts = line
            .strip_prefix("require ")
            .unwrap_or(line)
            .split_whitespace();
        let Some(module) = parts.next() else { continue };
        let Some(version) = parts.next().filter(|v| v.starts_with('v')) else {
            continue;
        };
        let name = match module {
            "github.com/gin-gonic/gin" => "Gin",
            "github.com/labstack/echo"
            | "github.com/labstack/echo/v4"
            | "github.com/labstack/echo/v5" => "Echo",
            "github.com/gofiber/fiber"
            | "github.com/gofiber/fiber/v2"
            | "github.com/gofiber/fiber/v3" => "Fiber",
            _ => continue,
        };
        return Some(label(name, version, 2));
    }
    None
}

fn composer(text: &str) -> Option<String> {
    let json: Value = serde_json::from_str(text).ok()?;
    let req = json.get("require")?;
    for (key, name) in [
        ("laravel/framework", "Laravel"),
        ("symfony/framework-bundle", "Symfony"),
        ("symfony/symfony", "Symfony"),
    ] {
        if let Some(ver) = req.get(key).and_then(Value::as_str) {
            return Some(label(name, ver, 1));
        }
    }
    None
}

pub(super) fn detect(files: &Files) -> Option<String> {
    if files.contains_key("tauri.conf.json") {
        return Some("Tauri".into());
    }
    if files.contains_key("ProjectSettings/ProjectVersion.txt") {
        return Some("Unity".into());
    }
    if files.contains_key("project.godot") {
        return Some("Godot".into());
    }
    for (path, text) in files {
        if path.ends_with(".uproject") {
            return Some("Unreal Engine".into());
        }
        if path.ends_with(".csproj")
            && roxmltree::Document::parse(text).is_ok_and(|doc| {
                doc.descendants().any(|n| {
                    n.is_element()
                        && (n.attribute("Sdk") == Some("Microsoft.NET.Sdk.Web")
                            || n.attribute("Include") == Some("Microsoft.AspNetCore.App"))
                })
            })
        {
            return Some("ASP.NET Core".into());
        }
        if matches!(*path, "pubspec.yaml" | "pubspec.yml")
            && text.lines().any(|l| l.trim().starts_with("flutter:"))
        {
            return Some("Flutter".into());
        }
        if path.ends_with(".pro")
            && text
                .lines()
                .any(|l| l.trim_start().starts_with("QT ") || l.starts_with("QT+="))
        {
            return Some("Qt".into());
        }
    }
    if let Some(s) = files.get("CMakeLists.txt")
        && s.lines().any(|l| {
            l.trim_start()
                .to_ascii_lowercase()
                .starts_with("find_package(qt")
        })
    {
        return Some("Qt".into());
    }
    if let Some(s) = files.get("Gemfile")
        && s.lines().any(|l| {
            l.trim_start().starts_with("gem 'rails'") || l.trim_start().starts_with("gem \"rails\"")
        })
    {
        return Some("Rails".into());
    }
    if let Some(s) = files
        .get("project.config.json")
        .and_then(|s| serde_json::from_str::<Value>(s).ok())
        && (s.get("miniprogramRoot").is_some() || s["compileType"] == "miniprogram")
    {
        return Some("WeChat Mini Program".into());
    }
    if files
        .get("oh-package.json5")
        .is_some_and(|s| s.contains("@ohos/") || s.contains("@kit.ArkUI"))
        || files
            .get("module.json5")
            .is_some_and(|s| s.contains(".ets") && s.contains("abilities"))
    {
        return Some("ArkUI".into());
    }
    files
        .get("go.mod")
        .and_then(|s| go(s))
        .or_else(|| files.get("composer.json").and_then(|s| composer(s)))
        .or_else(|| {
            files
                .get("Cargo.toml")
                .map(|s| cargo(s).unwrap_or_else(|| "Cargo".into()))
        })
}
