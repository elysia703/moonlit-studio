use crate::detect::{Files, priority};
use crate::visual;
use serde::Deserialize;
use std::{env, path::PathBuf};

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rules {
    #[serde(default)]
    pub rule: Vec<Rule>,
    #[serde(default)]
    pub style: std::collections::BTreeMap<String, visual::Style>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    name: String,
    pub file: String,
    contains: Option<String>,
    dependency: Option<String>,
    priority: Option<u8>,
    icon: Option<String>,
    color: Option<String>,
}

pub fn path() -> Option<PathBuf> {
    env::var_os("MOONLIT_RULES")
        .map(PathBuf::from)
        .or_else(|| env::home_dir().map(|p| p.join(".config/moonlit/rules.toml")))
}

pub fn safe_name(name: &str) -> bool {
    !name.trim().is_empty()
        && name.chars().count() <= 48
        && name
            .chars()
            .all(|c| c.is_alphanumeric() || " ._+#-".contains(c))
}

impl Rules {
    pub fn parse(text: &str) -> Result<Self, String> {
        let rules: Self = toml::from_str(text).map_err(|e| e.to_string())?;
        if rules.rule.len() > 64 {
            return Err("Maximum 64 rules".into());
        }
        for (name, style) in &rules.style {
            if !safe_name(name)
                || style
                    .icon
                    .as_deref()
                    .is_some_and(|s| !visual::valid_icon(s))
                || style
                    .color
                    .as_deref()
                    .is_some_and(|s| visual::rgb(s).is_none())
            {
                return Err(format!(
                    "Invalid style for {name}: expected one glyph or an empty icon, and #RRGGBB"
                ));
            }
        }
        for (i, r) in rules.rule.iter().enumerate() {
            if !safe_name(&r.name)
                || r.name.trim() != r.name
                || r.file.is_empty()
                || matches!(r.file.as_str(), "." | "..")
                || r.file.starts_with('!')
                || r.file.contains(['/', '\\', ':'])
                || r.file.chars().any(char::is_control)
                || r.icon.as_deref().is_some_and(|s| !visual::valid_icon(s))
                || r.color.as_deref().is_some_and(|s| visual::rgb(s).is_none())
                || r.contains.as_ref().is_some_and(|s| s.is_empty())
                || r.dependency.as_ref().is_some_and(|s| {
                    s.is_empty()
                        || !matches!(
                            r.file.as_str(),
                            "package.json" | "composer.json" | "Cargo.toml"
                        )
                })
                || r.priority == Some(0)
            {
                return Err(format!(
                    "Invalid rule #{}: check name, file, icon, color, dependency and priority",
                    i + 1
                ));
            }
        }
        Ok(rules)
    }
    pub fn choose(&self, files: &Files, mut winner: String) -> (String, Option<usize>) {
        let mut index = None;
        let mut best = priority(&winner);
        for (i, r) in self.rule.iter().enumerate() {
            let rank = r.priority.unwrap_or(100);
            let Some(text) = files.get(r.file.as_str()) else {
                continue;
            };
            if rank <= best || r.contains.as_ref().is_some_and(|s| !text.contains(s)) {
                continue;
            }
            if let Some(dep) = &r.dependency
                && !has_dep(&r.file, text, dep)
            {
                continue;
            }
            best = rank;
            winner = r.name.clone();
            index = Some(i);
        }
        (winner, index)
    }
    pub fn color(&self, index: Option<usize>) -> Option<&str> {
        self.rule.get(index?)?.color.as_deref()
    }
    pub fn icon(&self, index: Option<usize>) -> Option<&str> {
        self.rule.get(index?)?.icon.as_deref()
    }
}

fn has_dep(file: &str, text: &str, key: &str) -> bool {
    if file == "Cargo.toml" {
        return toml::from_str::<toml::Value>(text)
            .ok()
            .is_some_and(|v| v.get("dependencies").and_then(|d| d.get(key)).is_some());
    }
    let sections: &[&str] = if file == "package.json" {
        &[
            "dependencies",
            "devDependencies",
            "optionalDependencies",
            "peerDependencies",
        ]
    } else {
        &["require", "require-dev"]
    };
    serde_json::from_str::<serde_json::Value>(text).is_ok_and(|v| {
        sections
            .iter()
            .any(|s| v.get(*s).and_then(|d| d.get(key)).is_some())
    })
}
