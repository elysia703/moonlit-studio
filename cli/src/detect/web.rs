use super::label;
use serde_json::Value;
pub(super) fn web(text: &str) -> Option<String> {
    let json: Value = serde_json::from_str(text).ok()?;
    for (key, name) in [
        ("@tauri-apps/api", "Tauri"),
        ("@tauri-apps/cli", "Tauri"),
        ("electron", "Electron"),
        ("expo", "Expo"),
        ("react-native", "React Native"),
        ("@dcloudio/uni-app", "uni-app"),
        ("@tarojs/taro", "Taro"),
        ("next", "Next.js"),
        ("nuxt", "Nuxt"),
        ("astro", "Astro"),
        ("@sveltejs/kit", "SvelteKit"),
        ("@remix-run/react", "Remix"),
        ("@builder.io/qwik", "Qwik"),
        ("solid-js", "SolidJS"),
        ("@nestjs/core", "NestJS"),
        ("@angular/core", "Angular"),
        ("svelte", "Svelte"),
        ("vue", "Vue"),
        ("react", "React"),
        ("hono", "Hono"),
        ("fastify", "Fastify"),
        ("express", "Express"),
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
