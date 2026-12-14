//! Keep exact pre-install data and one revision per operation. Never overwrite drift.
use crate::studio::{Options, Result};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    io::Write,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

pub type Files = BTreeMap<PathBuf, Option<String>>;
#[derive(Serialize, Deserialize, Clone, Default, PartialEq)]
pub struct State {
    pub options: Option<Options>,
    pub original: Files,
    pub active: Files,
    pub previous: Option<u128>,
}

pub fn read_file(path: &Path) -> Result<Option<String>> {
    match path.symlink_metadata() {
        Ok(m) if !m.is_file() || m.len() > 16 * 1024 * 1024 => Err(format!(
            "Not a regular text file or exceeds 16 MiB: {}",
            path.display()
        )
        .into()),
        Ok(_) => Ok(Some(
            fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?,
        )),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.into()),
    }
}

pub fn load(dir: &Path, id: Option<u128>) -> Result<State> {
    let path = dir.join(id.map_or("state.json".into(), |id| format!("backup-{id}.json")));
    if path.is_symlink() {
        return Err("Refusing linked state file".into());
    }
    match fs::read_to_string(&path) {
        Ok(data) => Ok(serde_json::from_str(&data)?),
        Err(e) if id.is_none() && e.kind() == std::io::ErrorKind::NotFound => Ok(State::default()),
        Err(e) => Err(format!("{}: {e}", path.display()).into()),
    }
}

pub fn verify(files: &Files) -> Result<()> {
    for (path, expected) in files {
        if read_file(path)? != *expected {
            return Err(format!("{} changed outside Moonlit. Save your edits and reconcile with the last applied copy before retrying.",path.display()).into());
        }
    }
    Ok(())
}

fn put(path: &Path, value: Option<&str>) -> Result<()> {
    let Some(text) = value else {
        if path.try_exists()? {
            fs::remove_file(path)?;
        }
        return Ok(());
    };
    fs::create_dir_all(path.parent().unwrap())?;
    let tmp = path.with_extension(format!("moonlit-{}.tmp", std::process::id()));
    let mut opts = fs::OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    let mut file = opts.open(&tmp)?;
    let result = (|| -> Result<()> {
        if let Ok(meta) = path.metadata() {
            file.set_permissions(meta.permissions())?;
        }
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
        drop(file);
        fs::rename(&tmp, path)?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result
}

pub fn commit(dir: &Path, old: &State, mut next: State, dry: bool, yes: bool) -> Result<()> {
    let mut before = old.active.clone();
    for (path, original) in &next.original {
        if path.starts_with(dir) {
            return Err("Cannot manage a profile inside the backup directory".into());
        }
        before
            .entry(path.clone())
            .or_insert_with(|| original.clone());
    }
    verify(&before)?;
    let mut after = old.original.clone();
    after.extend(next.active.clone());
    let changes: Vec<_> = after
        .iter()
        .filter(|(path, v)| before.get(*path) != Some(*v))
        .collect();
    if changes.is_empty() && old.options == next.options {
        println!("Already up to date.");
        return Ok(());
    }
    for (path, value) in &changes {
        let action = if value.is_none() {
            "remove"
        } else if before[*path].is_some() {
            "replace"
        } else {
            "create"
        };
        println!("  {action:8} {}", path.display());
    }
    if dry {
        println!("Dry run. Nothing written.");
        return Ok(());
    }
    if !yes && !crate::studio::confirm("Apply these changes?", false)? {
        println!("Cancelled.");
        return Ok(());
    }
    fs::create_dir_all(dir)?;
    let lock = dir.join("write.lock");
    let handle = fs::File::create_new(&lock)
        .map_err(|e| format!("Cannot acquire {}: {e}", lock.display()))?;
    let result = (|| -> Result<()> {
        if load(dir, None)? != *old {
            return Err("Installation changed. Run again.".into());
        }
        verify(&before)?;
        let id = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let backup = dir.join(format!("backup-{id}.json"));
        if backup.try_exists()? {
            return Err("Backup conflict".into());
        }
        // The first backup also contains the files about to be adopted.
        let mut snapshot = old.clone();
        for (path, value) in &before {
            snapshot
                .original
                .entry(path.clone())
                .or_insert_with(|| value.clone());
        }
        put(&backup, Some(&serde_json::to_string_pretty(&snapshot)?))?;
        println!("Backup: {}", backup.display());
        if next.options.is_some() && next.previous == old.previous {
            next.previous = Some(id);
        }
        let mut done = vec![];
        let apply = (|| -> Result<()> {
            for &(path, value) in &changes {
                if read_file(path)? != before[path] {
                    return Err(format!("Concurrent change: {}", path.display()).into());
                }
                put(path, value.as_deref()).map_err(|e| format!("{}: {e}", path.display()))?;
                done.push(path);
            }
            let state = dir.join("state.json");
            if next.options.is_some() {
                put(&state, Some(&serde_json::to_string_pretty(&next)?))?;
            } else {
                put(&state, None)?;
            }
            Ok(())
        })();
        if let Err(error) = apply {
            for path in done.into_iter().rev() {
                if let Err(e) = put(path, before[path].as_deref()) {
                    eprintln!(
                        "Rollback failed for {}: {e}. See {}",
                        path.display(),
                        backup.display()
                    );
                }
            }
            return Err(error);
        }
        println!("Applied. Open a new terminal tab.");
        Ok(())
    })();
    drop(handle);
    fs::remove_file(lock)?;
    result
}
