use super::{Files, label};
pub(super) fn python(files: &Files) -> Option<String> {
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
    for name in [
        "Django",
        "FastAPI",
        "Flask",
        "Streamlit",
        "Gradio",
        "torch",
        "TensorFlow",
    ] {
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
                return Some(label(
                    if name == "torch" { "PyTorch" } else { name },
                    version,
                    2,
                ));
            }
        }
    }
    None
}
