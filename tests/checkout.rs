use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

const SIMPLE: &str = include_str!("fixtures/simple.nix");
const COMPUTED: &str = include_str!("fixtures/computed.nix");

struct Repo(PathBuf);

impl Repo {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("cleanup-{}-{name}", std::process::id()));
        fs::create_dir(&path).unwrap();
        let repo = Self(path);
        repo.git(&["init", "-q"]);
        repo
    }

    fn git(&self, args: &[&str]) -> Vec<u8> {
        let output = Command::new("git")
            .current_dir(&self.0)
            .args([
                "-c",
                "user.name=Test",
                "-c",
                "user.email=test@example.invalid",
                "-c",
                "commit.gpgSign=false",
            ])
            .args(args)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        output.stdout
    }

    fn write(&self, name: &str, text: &str) {
        let path = self.0.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
}

impl Drop for Repo {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn dry_run(handle: &str, path: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_nixpkgs-maintainer-cleanup"))
        .args(["--dry-run", handle])
        .arg(path)
        .output()
        .unwrap()
}

#[test]
fn reports_only_tracked_nix_files_and_leaves_the_checkout_unchanged() {
    let repo = Repo::new("tracked");
    repo.write("pkg with spaces.nix", SIMPLE);
    repo.write("pkgs/computed.nix", COMPUTED);
    repo.write("notes.txt", SIMPLE);
    repo.write(".gitignore", "ignored.nix\n");
    repo.git(&["add", "."]);
    repo.git(&["commit", "-qm", "fixture"]);
    repo.write("untracked.nix", SIMPLE);
    repo.write("ignored.nix", SIMPLE);
    let index = fs::read(repo.0.join(".git/index")).unwrap();

    let output = dry_run("alice", &repo.0.join("pkgs"));
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stderr.is_empty());
    let report = String::from_utf8(output.stdout).unwrap();
    assert!(
        report.contains("\"pkg with spaces.nix\":7: remove: lib.maintainers.alice"),
        "{report}"
    );
    assert!(
        report.contains("\"pkgs/computed.nix\":6: manual review: makeMaintainers alice"),
        "{report}"
    );
    assert!(
        report.contains("Files scanned: 2. Proposed removals: 1. Manual review: 1."),
        "{report}"
    );
    assert_eq!(report.lines().count(), 3);
    assert_eq!(fs::read(repo.0.join(".git/index")).unwrap(), index);
    assert!(repo.git(&["diff", "--exit-code"]).is_empty());
    assert!(repo.git(&["diff", "--cached", "--exit-code"]).is_empty());
    assert_eq!(
        fs::read_to_string(repo.0.join("untracked.nix")).unwrap(),
        SIMPLE
    );
    assert_eq!(
        fs::read_to_string(repo.0.join("ignored.nix")).unwrap(),
        SIMPLE
    );
}

#[test]
fn reads_working_tree_edits_and_continues_past_an_invalid_file() {
    let repo = Repo::new("dirty");
    repo.write("a-bad.nix", "{");
    repo.write("b-package.nix", "{}");
    repo.git(&["add", "."]);
    repo.write("b-package.nix", SIMPLE);
    let diff = repo.git(&["diff", "--binary"]);
    let output = dry_run("alice", &repo.0);
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(
        stderr.contains("a-bad.nix") && stderr.contains("Nix parse error"),
        "{stderr}"
    );
    let report = String::from_utf8(output.stdout).unwrap();
    assert!(
        report.contains("\"b-package.nix\":7: remove: lib.maintainers.alice"),
        "{report}"
    );
    assert_eq!(repo.git(&["diff", "--binary"]), diff);
}

#[test]
fn validates_the_handle_even_in_an_empty_checkout() {
    let repo = Repo::new("empty");
    let output = dry_run(" ", &repo.0);
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("handle must not be empty"));
    let output = dry_run("alice", &repo.0);
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("Files scanned: 0."));
}

#[cfg(unix)]
#[test]
fn does_not_follow_tracked_links_or_replaced_parent_directories() {
    use std::os::unix::fs::symlink;

    let repo = Repo::new("links");
    repo.write("outside/candidate.nix", SIMPLE);
    repo.write("pkgs/candidate.nix", SIMPLE);
    symlink("outside/candidate.nix", repo.0.join("link.nix")).unwrap();
    repo.git(&["add", "pkgs", "link.nix"]);
    let output = dry_run("alice", &repo.0);
    assert!(output.status.success());
    assert!(!String::from_utf8_lossy(&output.stdout).contains("link.nix"));

    fs::remove_dir_all(repo.0.join("pkgs")).unwrap();
    symlink("outside", repo.0.join("pkgs")).unwrap();
    let output = dry_run("alice", &repo.0);
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("pkgs/candidate.nix"));
    assert!(!String::from_utf8_lossy(&output.stdout).contains("remove:"));
}

fn apply(repo: &Repo) -> Output {
    Command::new(env!("CARGO_BIN_EXE_nixpkgs-maintainer-cleanup"))
        .args(["--apply", "alice"])
        .arg(&repo.0)
        .output()
        .unwrap()
}

#[test]
fn apply_writes_the_preview_and_a_clean_repeat_is_a_noop() {
    let repo = Repo::new("apply-preview");
    let before = include_str!("fixtures/preview/before.nix");
    let after = include_str!("fixtures/preview/after.nix");
    repo.write("pkg with spaces.nix", before);
    repo.write("pkgs/simple.nix", SIMPLE);
    repo.write("review.nix", COMPUTED);
    repo.git(&["add", "."]);
    repo.git(&["commit", "-qm", "input"]);
    let index = fs::read(repo.0.join(".git/index")).unwrap();
    let preview = dry_run("alice", &repo.0);
    assert!(preview.status.success());
    let output = apply(&repo);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stdout.starts_with(&preview.stdout));
    assert_eq!(fs::read(repo.0.join(".git/index")).unwrap(), index);
    assert_eq!(
        fs::read_to_string(repo.0.join("pkg with spaces.nix")).unwrap(),
        after
    );
    assert_eq!(
        fs::read_to_string(repo.0.join("pkgs/simple.nix")).unwrap(),
        SIMPLE.replace("lib.maintainers.alice", "")
    );
    assert_eq!(
        fs::read_to_string(repo.0.join("review.nix")).unwrap(),
        COMPUTED
    );
    assert_eq!(
        repo.git(&["diff", "--name-only"]),
        b"pkg with spaces.nix\npkgs/simple.nix\n"
    );
    let second_preview = dry_run("alice", &repo.0);
    assert!(second_preview.status.success());
    assert!(String::from_utf8_lossy(&second_preview.stdout).contains("Proposed removals: 0."));
    repo.git(&["commit", "-qam", "accept edits"]);
    let repeat = apply(&repo);
    assert!(repeat.status.success());
    assert!(String::from_utf8_lossy(&repeat.stdout).contains("Applied 0 removals in 0 files."));
    assert!(repo.git(&["status", "--porcelain"]).is_empty());
}

#[test]
fn apply_refuses_staged_unstaged_and_untracked_changes() {
    for change in ["staged", "unstaged", "untracked"] {
        let repo = Repo::new(change);
        repo.write("a.nix", SIMPLE);
        repo.write("notes", "original");
        repo.git(&["add", "."]);
        repo.git(&["commit", "-qm", "input"]);
        let name = if change == "untracked" {
            "extra"
        } else {
            "notes"
        };
        repo.write(name, "my change");
        if change == "staged" {
            repo.git(&["add", "notes"]);
        }
        let index = fs::read(repo.0.join(".git/index")).unwrap();
        let output = apply(&repo);
        assert_eq!(output.status.code(), Some(2));
        assert!(
            String::from_utf8_lossy(&output.stderr).contains("clean checkout"),
            "{change}"
        );
        assert_eq!(fs::read_to_string(repo.0.join("a.nix")).unwrap(), SIMPLE);
        assert_eq!(fs::read_to_string(repo.0.join(name)).unwrap(), "my change");
        assert_eq!(fs::read(repo.0.join(".git/index")).unwrap(), index);
    }
}

#[test]
fn apply_leaves_earlier_files_untouched_when_the_scan_is_incomplete() {
    let repo = Repo::new("apply-invalid");
    repo.write("a.nix", SIMPLE);
    repo.write("z.nix", "{");
    repo.git(&["add", "."]);
    repo.git(&["commit", "-qm", "input"]);
    let output = apply(&repo);
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("Nix parse error"));
    assert!(repo.git(&["status", "--porcelain"]).is_empty());
}

#[test]
fn apply_refuses_index_flags_that_hide_local_edits() {
    let repo = Repo::new("apply-hidden");
    repo.write("a.nix", SIMPLE);
    repo.git(&["add", "."]);
    repo.git(&["commit", "-qm", "input"]);
    repo.git(&["update-index", "--assume-unchanged", "a.nix"]);
    let edited = format!("# local change\n{SIMPLE}");
    repo.write("a.nix", &edited);
    assert!(repo.git(&["status", "--porcelain"]).is_empty());
    let output = apply(&repo);
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("assume-unchanged"));
    assert_eq!(fs::read_to_string(repo.0.join("a.nix")).unwrap(), edited);
}

#[cfg(unix)]
#[test]
fn apply_preserves_permissions_and_leaves_a_hard_link_untouched() {
    use std::os::unix::fs::PermissionsExt;
    let repo = Repo::new("apply-hardlink");
    repo.write("pkg.nix", SIMPLE);
    let file = repo.0.join("pkg.nix");
    fs::set_permissions(&file, fs::Permissions::from_mode(0o751)).unwrap();
    fs::hard_link(&file, repo.0.join("original.txt")).unwrap();
    repo.git(&["add", "."]);
    repo.git(&["commit", "-qm", "input"]);
    let output = apply(&repo);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        fs::metadata(file).unwrap().permissions().mode() & 0o777,
        0o751
    );
    assert_eq!(
        fs::read_to_string(repo.0.join("original.txt")).unwrap(),
        SIMPLE
    );
    assert_eq!(repo.git(&["diff", "--name-only"]), b"pkg.nix\n");
}
