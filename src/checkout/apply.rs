//! Install the planned working-tree edits. The Git index is never written.

use super::{git, regular_file};
use std::{
    fs,
    path::{Path, PathBuf},
};

pub(super) struct Edit {
    pub path: PathBuf,
    pub before: String,
    pub after: String,
}

pub(super) fn require_clean(root: &Path) -> Result<(), String> {
    let status = git(
        root,
        &[
            "status",
            "--porcelain=v1",
            "-z",
            "--untracked-files=all",
            "--ignore-submodules=none",
        ],
    )?;
    if !status.is_empty() {
        return Err("--apply requires a clean checkout. Inspect git status first.".into());
    }
    let entries = git(root, &["ls-files", "-v", "-z"])?;
    if entries
        .split(|&b| b == 0)
        .filter_map(|entry| entry.first())
        .any(|tag| *tag == b'S' || tag.is_ascii_lowercase())
    {
        return Err("--apply cannot verify a clean checkout with assume-unchanged or skip-worktree entries.".into());
    }
    Ok(())
}

fn checked_target(root: &Path, relative: &Path, expected: &str) -> Result<PathBuf, String> {
    let path = regular_file(root, relative)?;
    let current = fs::read(&path).map_err(|e| e.to_string())?;
    if current != expected.as_bytes() {
        return Err("file changed since it was previewed".into());
    }
    Ok(path)
}

fn prepare(root: &Path, stage: &Path, edits: &[Edit]) -> Result<(), String> {
    for (i, edit) in edits.iter().enumerate() {
        let path = checked_target(root, &edit.path, &edit.before)
            .map_err(|e| format!("{:?}: {e}", edit.path))?;
        let permissions = fs::metadata(&path)
            .map_err(|e| format!("could not read permissions for {:?}: {e}", edit.path))?
            .permissions();
        for (suffix, content) in [("new", &edit.after), ("old", &edit.before)] {
            let file = stage.join(format!("{i}.{suffix}"));
            fs::write(&file, content)
                .and_then(|()| fs::set_permissions(file, permissions.clone()))
                .map_err(|e| format!("could not prepare {:?}: {e}", edit.path))?;
        }
    }
    Ok(())
}

fn install(root: &Path, edit: &Edit, expected: &str, version: &Path) -> Result<(), String> {
    let target = checked_target(root, &edit.path, expected)?;
    fs::rename(version, target).map_err(|e| e.to_string())
}

pub(super) fn write_edits(root: &Path, edits: &[Edit]) -> Result<(), String> {
    if edits.is_empty() {
        return Ok(());
    }
    // One private directory on the checkout filesystem also serializes apply runs.
    let stage = root.join(".nixpkgs-maintainer-cleanup.apply");
    let mut dir = fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        dir.mode(0o700);
    }
    dir.create(&stage)
        .map_err(|e| format!("could not create {stage:?}: {e}"))?;

    let mut retain_backups = false;
    // Git ignores the empty directory, so recheck cleanliness while holding it.
    let result = require_clean(root)
        .and_then(|()| prepare(root, &stage, edits))
        .and_then(|()| {
            for (i, edit) in edits.iter().enumerate() {
                if let Err(e) = install(root, edit, &edit.before, &stage.join(format!("{i}.new"))) {
                    let mut error = format!("could not apply {:?}: {e}", edit.path);
                    for (j, previous) in edits[..i].iter().enumerate().rev() {
                        if let Err(e) = install(
                            root,
                            previous,
                            &previous.after,
                            &stage.join(format!("{j}.old")),
                        ) {
                            retain_backups = true;
                            error.push_str(&format!(
                                "\ncould not restore {:?} from {stage:?}/{j}.old: {e}",
                                previous.path
                            ));
                        }
                    }
                    return Err(error);
                }
            }
            Ok(())
        });
    if !retain_backups {
        if let Err(e) = fs::remove_dir_all(&stage) {
            let outcome = result.err().unwrap_or_else(|| "Edits were applied.".into());
            return Err(format!("{outcome}\nCould not remove {stage:?}: {e}"));
        }
    }
    result
}
