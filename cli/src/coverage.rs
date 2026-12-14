use super::*;
use crate::tests::check;
use rules::Rules;

#[test]
fn swiftui_is_an_import_not_a_filename() {
    for text in [
        "import SwiftUI",
        "@preconcurrency import SwiftUI // UI",
        "public import SwiftUI",
        "import struct SwiftUI.View",
        "#if canImport(SwiftUI)\nimport SwiftUI\n#endif",
    ] {
        check("Views/ContentView.swift", text, "SwiftUI");
    }
    for text in [
        "import UIKit",
        "// import SwiftUI",
        "import SwiftUIExtras",
        "/*\n/* inner */\nimport SwiftUI\n*/",
        "let s = \"\"\"\nimport SwiftUI\n\"\"\"",
        "@main struct Foo: App {}",
    ] {
        check("SwiftUI.swift", text, "");
    }
    check(
        "Package.swift",
        r#".package(url:"https://github.com/vapor/vapor.git",from:"4.0.0")"#,
        "Vapor",
    );
}

#[test]
fn web_and_mobile() {
    for (key, name) in [
        ("expo", "Expo"),
        ("react-native", "React Native"),
        ("express", "Express"),
        ("fastify", "Fastify"),
        ("@nestjs/core", "NestJS"),
        ("astro", "Astro"),
        ("@sveltejs/kit", "SvelteKit"),
        ("solid-js", "SolidJS"),
        ("hono", "Hono"),
        ("@remix-run/react", "Remix"),
        ("@builder.io/qwik", "Qwik"),
        ("@dcloudio/uni-app", "uni-app"),
        ("@tarojs/taro", "Taro"),
    ] {
        check(
            "package.json",
            &serde_json::json!({"dependencies":{(key):"^2.3.4"}}).to_string(),
            &format!("{name} 2"),
        );
    }
    check(
        "package.json",
        r#"{"dependencies":{"react":"19","react-native":"0.83","expo":"55"}}"#,
        "Expo 55",
    );
    check(
        "package.json",
        r#"{"dependencies":{"express":"5","@nestjs/core":"11"}}"#,
        "NestJS 11",
    );
    check(
        "package.json",
        r#"{"dependencies":{"svelte":"5","@sveltejs/kit":"2"}}"#,
        "SvelteKit 2",
    );
    check(
        "project.config.json",
        r#"{"compileType":"miniprogram"}"#,
        "WeChat Mini Program",
    );
    check(
        "module.json5",
        "abilities: [{srcEntry: 'main.ets'}]",
        "ArkUI",
    );
}

#[test]
fn servers_and_ai() {
    for (key, name) in [
        ("io.quarkus", "Quarkus"),
        ("io.micronaut", "Micronaut"),
        ("io.ktor", "Ktor"),
        ("androidx.compose", "Jetpack Compose"),
        ("com.baomidou:mybatis-plus", "MyBatis-Plus"),
    ] {
        check(
            "build.gradle.kts",
            &format!("implementation(\"{key}:lib\")"),
            name,
        );
    }
    check(
        "build.gradle",
        "id 'org.springframework.boot'\nimplementation 'com.baomidou:mybatis-plus'",
        "Spring Boot",
    );
    check(
        "App.csproj",
        r#"<Project Sdk="Microsoft.NET.Sdk.Web"/>"#,
        "ASP.NET Core",
    );
    check("App.csproj", r#"<Project Sdk="Microsoft.NET.Sdk"/>"#, "");
    check("Gemfile", "gem 'rails', '~> 8'", "Rails");
    check(
        "composer.json",
        r#"{"require":{"laravel/framework":"^12"}}"#,
        "Laravel 12",
    );
    check(
        "composer.json",
        r#"{"require":{"symfony/framework-bundle":"7.2"}}"#,
        "Symfony 7",
    );
    for (key, name) in [
        ("gin-gonic/gin", "Gin"),
        ("labstack/echo/v4", "Echo"),
        ("gofiber/fiber/v2", "Fiber"),
    ] {
        check(
            "go.mod",
            &format!("require github.com/{key} v1.3.2"),
            &format!("{name} 1.3"),
        );
    }
    for (key, name) in [
        ("torch", "PyTorch"),
        ("tensorflow", "TensorFlow"),
        ("streamlit", "Streamlit"),
        ("gradio", "Gradio"),
    ] {
        check(
            "requirements.txt",
            &format!("{key}==2.0.4"),
            &format!("{name} 2.0"),
        );
    }
}

#[test]
fn rust_and_games() {
    for (key, name) in [
        ("axum", "Axum"),
        ("bevy", "Bevy"),
        ("rocket", "Rocket"),
        ("actix-web", "Actix Web"),
    ] {
        check(
            "Cargo.toml",
            &format!("[dependencies]\n{key}='0.8'"),
            &format!("{name} 0.8"),
        );
    }
    check(
        "ProjectSettings/ProjectVersion.txt",
        "m_EditorVersion: 6000",
        "Unity",
    );
    check("project.godot", "config_version=5", "Godot");
    check("Game.uproject", "{}", "Unreal Engine");
    check("CMakeLists.txt", "find_package(Qt6 REQUIRED)", "Qt");
}

#[test]
fn rules_have_priority_and_never_run_commands() {
    let text = r#"
    [[rule]]
    name="低优先级"
    file="package.json"
    priority=50
    [[rule]]
    name="My UI"
    icon="★"
    file="package.json"
    dependency="@local/ui"
    contains="react"
    [[rule]]
    name="Second"
    file="package.json"
    priority=70
    "#;
    let rules = Rules::parse(text).unwrap();
    let files = BTreeMap::from([(
        "package.json",
        r#"{"dependencies":{"react":"19","@local/ui":"1"}}"#.to_owned(),
    )]);
    assert_eq!(rules.choose(&files, "React 19".into()).0, "My UI");
    assert_eq!(
        rules.icon(rules.choose(&files, "React 19".into()).1),
        Some("★")
    );
    assert_eq!(rules.choose(&files, "SwiftUI".into()).0, "My UI");
    let files = BTreeMap::from([(
        "package.json",
        r#"{"scripts":{"react":"@local/ui"}}"#.to_owned(),
    )]);
    assert_eq!(rules.choose(&files, "SwiftUI".into()).0, "SwiftUI");
    assert_eq!(rules.choose(&files, "React 19".into()).0, "Second");
    for bad in [
        "command='hello'",
        "priority=999",
        "contains=''",
        "unknown=true",
    ] {
        assert!(Rules::parse(&format!("[[rule]]\nname='Bad'\nfile='demo'\n{bad}")).is_err());
    }
    assert!(Rules::parse("[[rule]]\nfile='../outside'\nname='Bad'").is_err());
}

#[test]
fn xcode_cache_and_rule_changes() {
    let dir = env::temp_dir().join(format!(
        "moonlit-xcode-{}-{}",
        std::process::id(),
        key(std::time::SystemTime::now())
    ));
    fs::create_dir(&dir).unwrap();
    fs::create_dir(dir.join("Demo.xcodeproj")).unwrap();
    fs::create_dir(dir.join("Demo")).unwrap();
    let view = dir.join("Demo/ContentView.swift");
    let cache = dir.join("cache");
    let run = |s: &str| detect_project(&dir, Some(&cache), &Rules::parse(s).unwrap(), key(s));
    fs::write(&view, "import UIKit").unwrap();
    assert_eq!(run("").0, "");
    fs::write(&view, "import SwiftUI").unwrap();
    assert_eq!(run(""), ("SwiftUI".into(), "miss", None));
    assert_eq!(run("").1, "hit");
    fs::write(dir.join(".demo"), "ok").unwrap();
    let custom = "[[rule]]\nname='New'\nfile='.demo'";
    assert_eq!(run(custom).0, "New");
    assert_eq!(run(&custom.replace("New", "改名")).0, "改名");
    assert_eq!(run("").0, "SwiftUI");
    fs::remove_dir_all(dir).unwrap();
}
