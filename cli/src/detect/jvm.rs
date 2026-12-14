use super::label;
use regex::Regex;
pub(super) fn maven(text: &str) -> Option<String> {
    let doc = roxmltree::Document::parse(text).ok()?;
    let root = doc.root_element();
    if !root.has_tag_name("project") {
        return None;
    }
    let mut found = false;
    let mut secondary = None;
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
        if let Some(name) = framework(&format!("{}:{}", child("groupId"), child("artifactId"))) {
            secondary.get_or_insert(name);
        }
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
    Some(
        if found {
            "Spring Boot"
        } else {
            secondary.unwrap_or("Maven")
        }
        .into(),
    )
}

pub(super) fn gradle(text: &str) -> String {
    let comments = Regex::new(r"(?s)/\*.*?\*/|//[^\n]*").unwrap();
    let clean = comments.replace_all(text, "");
    let plugin = Regex::new(r#"(?-u)\bid\s*\(?\s*["']org\.springframework\.boot["']\s*\)?(?:\s*version\s*\(?\s*["']([0-9.]+))?"#).unwrap();
    if let Some(c) = plugin.captures(&clean) {
        return label("Spring Boot", c.get(1).map_or("", |m| m.as_str()), 2);
    }
    if clean.contains("org.springframework.boot:spring-boot-") {
        "Spring Boot"
    } else {
        framework(&clean).unwrap_or("Gradle")
    }
    .into()
}

fn framework(s: &str) -> Option<&'static str> {
    [
        ("io.quarkus", "Quarkus"),
        ("io.micronaut", "Micronaut"),
        ("io.ktor", "Ktor"),
        ("androidx.compose", "Jetpack Compose"),
        ("org.jetbrains.kotlin.plugin.compose", "Jetpack Compose"),
        ("com.baomidou:mybatis-plus", "MyBatis-Plus"),
    ]
    .into_iter()
    .find(|(key, _)| s.contains(key))
    .map(|(_, name)| name)
}
