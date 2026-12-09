//! Read-only reporting for a Git working tree.

use std::{fs, path::Path, process::Command};

use nixpkgs_maintainer_cleanup::{preview_source, scan::validate_handle, RemovalPreview};

fn git(directory: &Path, args: &[&str]) -> Result<Vec<u8>, String> {
    let output = Command::new("git")
        .arg("--no-optional-locks")
        .args(args)
        .current_dir(directory)
        .output()
        .map_err(|error| format!("could not run git in {directory:?}: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "git {} in {directory:?}: {}",
            args[0],
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    Ok(output.stdout)
}

fn git_path(bytes: &[u8]) -> Result<&Path, String> {
    #[cfg(unix)]
    {
        use std::{ffi::OsStr, os::unix::ffi::OsStrExt};
        Ok(Path::new(OsStr::from_bytes(bytes)))
    }
    #[cfg(not(unix))]
    {
        std::str::from_utf8(bytes)
            .map(Path::new)
            .map_err(|e| format!("invalid Git path: {e}"))
    }
}

fn preview_file(root: &Path, relative: &Path, handle: &str) -> Result<RemovalPreview, String> {
    let path = root.join(relative);
    let resolved = fs::canonicalize(&path).map_err(|e| e.to_string())?;
    if resolved != path || !resolved.starts_with(root) {
        return Err("tracked path goes through a link".into());
    }
    if !fs::symlink_metadata(&path)
        .map_err(|e| e.to_string())?
        .is_file()
    {
        return Err("tracked path is not a regular file".into());
    }
    let source = fs::read_to_string(&path).map_err(|e| e.to_string())?;
    preview_source(&source, handle)
}

pub fn dry_run(handle: &str, checkout: &Path) -> Result<(), String> {
    validate_handle(handle)?;
    let top = git(checkout, &["rev-parse", "--show-toplevel"])?;
    let root = git_path(top.strip_suffix(b"\n").unwrap_or(&top))?
        .canonicalize()
        .map_err(|e| format!("could not resolve checkout root: {e}"))?;
    let inventory = git(&root, &["ls-files", "--stage", "-z", "--", "*.nix"])?;
    let mut scanned = 0;
    let mut removals = 0;
    let mut reviews = 0;
    let mut errors = 0;
    let mut last_path = None;

    // Each NUL-terminated record is "mode object stage<TAB>path".
    for entry in inventory
        .split(|&b| b == 0)
        .filter(|entry| !entry.is_empty())
    {
        let tab = entry
            .iter()
            .position(|&b| b == b'\t')
            .ok_or("invalid git ls-files record")?;
        let header = &entry[..tab];
        let path = git_path(&entry[tab + 1..])?;
        // An unresolved merge can have several index stages for the same path.
        if last_path.replace(path) == Some(path) {
            continue;
        }
        if !header.ends_with(b" 0") {
            eprintln!("{path:?}: unresolved Git merge");
            errors += 1;
            continue;
        }
        if !header.starts_with(b"100644 ") && !header.starts_with(b"100755 ") {
            continue;
        }

        match preview_file(&root, path, handle) {
            Ok(preview) => {
                scanned += 1;
                removals += preview.removals.len();
                reviews += preview.manual_review.len();
                for finding in preview.removals {
                    println!(
                        "{path:?}:{}: remove: {}",
                        finding.line,
                        finding.expression.trim()
                    );
                }
                for finding in preview.manual_review {
                    println!(
                        "{path:?}:{}: manual review: {}",
                        finding.line,
                        finding.expression.trim()
                    );
                }
            }
            Err(error) => {
                eprintln!("{path:?}: {error}");
                errors += 1;
            }
        }
    }
    println!("Files scanned: {scanned}. Proposed removals: {removals}. Manual review: {reviews}.");
    if errors > 0 {
        return Err(format!("Incomplete dry run. Files with errors: {errors}."));
    }
    Ok(())
}
