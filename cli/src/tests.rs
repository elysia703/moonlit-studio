use super::*;

#[test]
fn starship_only_triggers_for_supported_manifests() {
    let config: toml::Value = toml::from_str(include_str!("../../starship.toml")).unwrap();
    let module = &config["custom"]["moonlit"];
    assert_eq!(module["disabled"].as_bool(), Some(true));
    let triggers: Vec<_> = module["detect_files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    assert_eq!(triggers, detect::FILES);
}

pub(super) fn check(file: &str, text: &str, expected: &str) {
    assert_eq!(
        detect::identify(&BTreeMap::from([(file, text.to_owned())])),
        expected,
        "{text}"
    );
}

#[test]
fn web_priority_and_untrusted_input() {
    for (key, expected) in [
        ("react", "React"),
        ("vue", "Vue"),
        ("next", "Next.js"),
        ("nuxt", "Nuxt"),
        ("@angular/core", "Angular"),
        ("svelte", "Svelte"),
        ("electron", "Electron"),
        ("@tauri-apps/api", "Tauri"),
    ] {
        let json = serde_json::json!({"devDependencies": { (key): "^19.2.0", "vite":"7"}});
        check("package.json", &json.to_string(), &format!("{expected} 19"));
    }
    check(
        "package.json",
        r#"{"dependencies":{"react":"19","next":"^15.3.0"}}"#,
        "Next.js 15",
    );
    check(
        "package.json",
        r#"{"dependencies":{"vue":"3","nuxt":"4"}}"#,
        "Nuxt 4",
    );
    check(
        "package.json",
        r#"{"dependencies":{"react":"workspace:*"},"scripts":{"install":"exit 1"}}"#,
        "React",
    );
    check(
        "package.json",
        r#"{"dependencies":{"react":"19 || 20"}}"#,
        "React",
    );
    check("package.json", r#"{"scripts":{"dev":"react"}}"#, "");
    check("package.json", "{bad", "");
}

#[test]
fn jvm() {
    check("pom.xml", "<project/>", "Maven");
    check(
        "pom.xml",
        r#"<project><properties><boot>3.5.8</boot></properties><parent><groupId>org.springframework.boot</groupId><artifactId>spring-boot-starter-parent</artifactId><version>${boot}</version></parent></project>"#,
        "Spring Boot 3.5",
    );
    check(
        "build.gradle",
        "// id 'org.springframework.boot'\nplugins { id 'java' }",
        "Gradle",
    );
    check(
        "build.gradle",
        "id 'org.springframework.boot' version '3.4.1'",
        "Spring Boot 3.4",
    );
    check(
        "build.gradle.kts",
        r#"id("org.springframework.boot") version "4.1.1""#,
        "Spring Boot 4.1",
    );
}

#[test]
fn python_and_native() {
    check(
        "requirements.txt",
        "# django\nflask-login==1\nFastAPI[standard]>=0.115.2",
        "FastAPI 0.115",
    );
    check("requirements.txt", "Flask==3.1.0", "Flask 3.1");
    check(
        "pyproject.toml",
        "[project]\ndependencies=['Django>=5.2,<6']",
        "Django 5.2",
    );
    check(
        "pyproject.toml",
        "[tool.poetry.dependencies]\nflask='^3.0'",
        "Flask 3.0",
    );
    check("Cargo.toml", "[package]\nname='demo'", "Cargo");
    check("Cargo.toml", "[dependencies]\ntauri='2'", "Tauri");
    check(
        "pubspec.yaml",
        "dependencies:\n  flutter:\n    sdk: flutter",
        "Flutter",
    );
}

#[test]
fn cache_tracks_edits_additions_and_removals() {
    let dir = env::temp_dir().join(format!(
        "moonlit-test-{}-{}",
        std::process::id(),
        key(std::time::SystemTime::now())
    ));
    fs::create_dir(&dir).unwrap();
    let cache = dir.join("cache");
    let run = || detect_project(&dir, Some(&cache), &rules::Rules::default(), 0);
    assert_eq!(run().1, "no manifest");
    let manifest = dir.join("package.json");
    fs::write(&manifest, "{}").unwrap();
    assert_eq!(run(), ("".into(), "miss", None));
    assert_eq!(run().1, "hit");
    fs::write(&manifest, r#"{"dependencies":{"react":"^19"}}"#).unwrap();
    assert_eq!(run(), ("React 19".into(), "miss", None));
    assert_eq!(run().1, "hit");
    let extra = dir.join("tauri.conf.json");
    fs::write(&extra, "{}").unwrap();
    assert_eq!(run(), ("Tauri".into(), "miss", None));
    fs::remove_file(extra).unwrap();
    assert_eq!(run(), ("React 19".into(), "miss", None));
    fs::remove_dir_all(dir).unwrap();
}
