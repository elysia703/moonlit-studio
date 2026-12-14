use crate::rules::Rules;
use serde::Deserialize;

// Exact badge names, Nerd Font glyphs, and icon-only RGB accents.
// Keep this table compiled into the binary; no palette file on the prompt path.
const BADGES: &[(&str, &str, u32)] = &[
    ("React", "", 0x61dafb),
    ("Vue", "", 0x42d392),
    ("Next.js", "", 0xd8dee9),
    ("Nuxt", "", 0x43dfab),
    ("Angular", "", 0xf7768e),
    ("Svelte", "", 0xff8059),
    ("SvelteKit", "", 0xff9766),
    ("Astro", "", 0xc4a7ff),
    ("Remix", "", 0xb6bffa),
    ("SolidJS", "", 0x79b7ff),
    ("Qwik", "", 0xb39bff),
    ("Express", "", 0xd8dee9),
    ("NestJS", "", 0xf06292),
    ("Fastify", "", 0xd8dee9),
    ("Hono", "", 0xff9664),
    ("SwiftUI", "󰀵", 0x65b7ff),
    ("Flutter", "", 0x54c5f8),
    ("Electron", "", 0x9feaf9),
    ("Tauri", "", 0xffc66d),
    ("Expo", "", 0xd8dee9),
    ("React Native", "", 0x61dafb),
    ("uni-app", "", 0x74d7a3),
    ("Taro", "", 0x89b4fa),
    ("WeChat Mini Program", "", 0x7dd3cf),
    ("ArkUI", "", 0x80bfff),
    ("Qt", "", 0x8fd969),
    ("Spring Boot", "", 0x8dc96a),
    ("Quarkus", "", 0x65b7ff),
    ("Micronaut", "", 0xa4cfef),
    ("Ktor", "", 0xb79df2),
    ("Jetpack Compose", "", 0x76d7ae),
    ("MyBatis-Plus", "", 0x7dd3cf),
    ("Maven", "", 0xf78dae),
    ("Gradle", "", 0x8ed6cc),
    ("Django", "", 0x67d7a4),
    ("FastAPI", "", 0x5ed6c0),
    ("Flask", "", 0xd8dee9),
    ("Streamlit", "", 0xff757d),
    ("Gradio", "", 0xffaf69),
    ("PyTorch", "", 0xff8966),
    ("TensorFlow", "", 0xffb454),
    ("Axum", "", 0x93b7ff),
    ("Actix Web", "", 0x8cdad3),
    ("Rocket", "", 0xf7768e),
    ("Bevy", "", 0xd8dee9),
    ("Cargo", "", 0xe7aa76),
    ("Unity", "", 0xd8dee9),
    ("Unreal Engine", "", 0xa9c9ff),
    ("Godot", "", 0x74b9ed),
    ("ASP.NET Core", "", 0xb79df2),
    ("Rails", "", 0xf7768e),
    ("Laravel", "", 0xff6b6b),
    ("Symfony", "", 0xd8dee9),
    ("Gin", "", 0x7dcfff),
    ("Echo", "", 0x7dd3cf),
    ("Fiber", "", 0x94baff),
    ("Vapor", "", 0xbb9af7),
];

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Style {
    pub icon: Option<String>,
    pub color: Option<String>,
}

pub fn rgb(s: &str) -> Option<u32> {
    let digits = s.strip_prefix('#')?;
    if digits.len() != 6 || !digits.bytes().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    u32::from_str_radix(digits, 16).ok()
}

pub fn valid_icon(icon: &str) -> bool {
    icon.is_empty()
        || (icon.chars().count() == 1
            && !icon
                .chars()
                .any(|c| c.is_control() || c.is_whitespace() || c.is_ascii()))
}

fn paint(text: &str, color: u32, ansi: bool) -> String {
    if !ansi {
        return text.to_owned();
    }
    let [_, r, g, b] = color.to_be_bytes();
    format!("\x1b[38;2;{r};{g};{b}m{text}\x1b[0m")
}

pub fn render(label: &str, rules: &Rules, index: Option<usize>, ansi: bool, theme: &str) -> String {
    // A user-defined name may legitimately end in a number.
    let (name, version) = if index.is_none() {
        label
            .rsplit_once(' ')
            .filter(|(_, v)| {
                v.split('.')
                    .all(|n| !n.is_empty() && n.bytes().all(|c| c.is_ascii_digit()))
            })
            .unwrap_or((label, ""))
    } else {
        (label, "")
    };
    let (_, glyph, accent) = BADGES
        .iter()
        .copied()
        .find(|b| b.0 == name)
        .unwrap_or((name, "", 0x7dd3cf));
    let style = rules.style.get(name);
    let glyph = rules
        .icon(index)
        .or_else(|| style?.icon.as_deref())
        .unwrap_or(glyph);
    let colors =
        crate::theme::palette(theme).unwrap_or_else(|_| crate::theme::palette("night").unwrap());
    let name_color = rgb(&colors.foreground).unwrap();
    let version_color = rgb(&colors.muted).unwrap();
    let accent = rules
        .color(index)
        .or_else(|| style?.color.as_deref())
        .and_then(rgb)
        .unwrap_or_else(|| {
            if theme == "dawn" {
                let [_, r, g, b] = accent.to_be_bytes();
                u32::from_be_bytes([0, r / 2, g / 2, b / 2])
            } else {
                accent
            }
        });
    let mut parts = Vec::with_capacity(3);
    if !glyph.is_empty() {
        parts.push(paint(glyph, accent, ansi));
    }
    parts.push(paint(name, name_color, ansi));
    if !version.is_empty() {
        parts.push(paint(version, version_color, ansi));
    }
    parts.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn full_names_and_user_accents() {
        let r = Rules::parse(
            "[style.'React Native']\ncolor='#123456'\nicon=''\n[style.Flask]\nicon=''",
        )
        .unwrap();
        assert_eq!(
            render("React Native 0", &r, None, true, "night"),
            "\x1b[38;2;18;52;86m\x1b[0m \x1b[38;2;192;202;245mReact Native\x1b[0m \x1b[38;2;139;153;189m0\x1b[0m"
        );
        assert_eq!(render("React 19", &r, None, false, "night"), " React 19");
        assert_eq!(render("Flask 3.1", &r, None, false, "night"), "Flask 3.1");
        assert_eq!(
            render("Unknown 2", &r, Some(0), true, "night"),
            paint("Unknown 2", 0xc0caf5, true)
        );
        assert!(Rules::parse("[style.React]\ncolor='#12345Z'").is_err());
        assert!(Rules::parse("[style.React]\nicon='bad'").is_err());
    }
    #[test]
    fn unique_badges_and_distinct_language_icons() {
        let config: toml::Value = toml::from_str(include_str!("../../starship.toml")).unwrap();
        let mut seen = std::collections::BTreeSet::new();
        for &(name, glyph, _) in BADGES {
            assert!(seen.insert(name) && valid_icon(glyph), "{name}");
            for lang in [
                "swift", "rust", "java", "kotlin", "python", "nodejs", "golang", "ruby", "dotnet",
                "php", "dart", "zig", "c", "cpp",
            ] {
                assert_ne!(
                    config[lang]["symbol"].as_str(),
                    Some(glyph),
                    "{name} vs {lang}"
                );
            }
            assert_ne!(
                config["custom"]["typescript"]["symbol"].as_str(),
                Some(glyph)
            );
        }
        assert_eq!(seen.len(), 57);
    }
}
