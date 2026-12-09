use std::{
    fs,
    path::Path,
    process::{Command, Output},
};

fn preview(handle: &str, name: &str) -> Output {
    let path = Path::new("tests/fixtures").join(name);
    let before = fs::read(&path).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_nixpkgs-maintainer-cleanup"))
        .args(["--preview", handle])
        .arg(&path)
        .output()
        .unwrap();
    assert_eq!(fs::read(&path).unwrap(), before);
    output
}

#[test]
fn preview_is_lossless_and_idempotent() {
    let expected = include_bytes!("fixtures/preview/after.nix");
    for file in ["preview/before.nix", "preview/after.nix"] {
        let output = preview("alice", file);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(output.stdout, expected);
        assert!(output.stderr.is_empty());
    }
}

#[test]
fn computed_reference_is_preserved_and_reported() {
    let output = preview("alice", "computed.nix");
    assert!(output.status.success());
    assert_eq!(output.stdout, include_bytes!("fixtures/computed.nix"));
    assert!(String::from_utf8(output.stderr)
        .unwrap()
        .contains("line 6: manual review"));
}
