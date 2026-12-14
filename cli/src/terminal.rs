use crate::{studio::Result, theme};
use jsonc_parser::cst::{CstInputValue as Input, CstObject, CstRootNode};
use serde_json::Value;

fn set(obj: &CstObject, key: &str, val: &str) {
    if let Some(prop) = obj.get(key) {
        prop.set_value(val.into());
    } else {
        obj.append(key, val.into());
    }
}

// Change only managed properties; keep user comments, key ordering, and profile overrides.
pub fn merge(target: &str, source: &str, name: &str) -> Result<String> {
    let bom = if source.starts_with('\u{feff}') {
        "\u{feff}"
    } else {
        ""
    };
    let root = CstRootNode::parse(&source[bom.len()..], &Default::default())?;
    let obj = root
        .object_value_or_create()
        .ok_or("Expected a JSON settings object")?;
    let data: Value = serde_json::from_str(theme::asset(name, target)?.1)?;
    if target == "wt" {
        let schemes = obj
            .array_value_or_create("schemes")
            .ok_or("schemes must be an array")?;
        let title = theme::title(name);
        let mut found = None;
        for node in schemes.elements() {
            let Some(s) = node.as_object() else { continue };
            if s.get("name")
                .and_then(|p| p.value())
                .and_then(|n| n.as_string_lit())
                .and_then(|s| s.decoded_value().ok())
                .as_deref()
                == Some(&title)
            {
                if found.is_some() {
                    return Err("Duplicate Moonlit scheme names in settings".into());
                }
                found = Some(s);
            }
        }
        let scheme =
            found.unwrap_or_else(|| schemes.append(Input::Object(vec![])).as_object().unwrap());
        for (key, value) in data.as_object().unwrap() {
            set(&scheme, key, value.as_str().unwrap());
        }
        let defaults = obj
            .object_value_or_create("profiles")
            .and_then(|o| o.object_value_or_create("defaults"))
            .ok_or("Expected profiles.defaults object")?;
        set(&defaults, "colorScheme", &title);
    } else {
        let key = "workbench.colorCustomizations";
        let colors = obj
            .object_value_or_create(key)
            .ok_or("Expected workbench.colorCustomizations object")?;
        for (k, v) in data[key].as_object().unwrap() {
            set(&colors, k, v.as_str().unwrap());
        }
    }
    let output = root.to_string();
    CstRootNode::parse(&output, &Default::default())?;
    Ok(format!("{bom}{output}"))
}
