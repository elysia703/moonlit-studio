use crate::{detect, rules::Rules};
use std::{collections::BTreeSet, fs, path::Path, time::SystemTime};

pub const LIMIT: u64 = 1024 * 1024;
type Stamps = Vec<(String, u64, Option<SystemTime>)>;

// No recursive workspace crawl. Only visit conventional Swift source locations.
fn directory(path: &Path) -> bool {
    path.symlink_metadata().is_ok_and(|m| m.is_dir())
}

fn entries(path: &Path) -> impl Iterator<Item = String> {
    fs::read_dir(path)
        .into_iter()
        .flatten()
        .take(2048)
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
}

pub fn snapshot(dir: &Path, rules: &Rules) -> Stamps {
    let mut names: BTreeSet<String> = detect::FILES.iter().map(|s| s.to_string()).collect();
    names.extend(rules.rule.iter().map(|r| r.file.clone()));
    if directory(&dir.join("ProjectSettings")) {
        names.insert("ProjectSettings/ProjectVersion.txt".into());
    }
    let mut swift_dirs =
        BTreeSet::from(["App".to_owned(), "Views".to_owned(), "Sources".to_owned()]);
    for name in entries(dir) {
        let path = Path::new(&name);
        match path.extension().and_then(|s| s.to_str()) {
            Some("swift" | "csproj" | "uproject" | "pro") => {
                names.insert(name);
            }
            Some("xcodeproj" | "xcworkspace") => {
                if let Some(base) = path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .filter(|s| !matches!(*s, "." | ".."))
                {
                    swift_dirs.insert(base.into());
                }
            }
            _ => {}
        }
    }
    if directory(&dir.join("Sources")) {
        for sub in entries(&dir.join("Sources")).take(16) {
            swift_dirs.insert(format!("Sources/{sub}"));
        }
    }
    for sub in swift_dirs.into_iter().take(24) {
        let folder = dir.join(&sub);
        if !directory(&folder) {
            continue;
        }
        for name in entries(&folder).filter(|s| s.ends_with(".swift")) {
            names.insert(format!("{sub}/{name}"));
        }
    }
    let mut stamps = vec![];
    let mut dynamic = 0;
    for name in names {
        let extra =
            !detect::FILES.contains(&name.as_str()) && !rules.rule.iter().any(|r| r.file == name);
        if extra && dynamic >= 64 {
            continue;
        }
        if let Ok(m) = dir.join(&name).symlink_metadata()
            && m.is_file()
            && m.len() <= LIMIT
        {
            stamps.push((name, m.len(), m.modified().ok()));
            if extra {
                dynamic += 1;
            }
        }
    }
    stamps
}
