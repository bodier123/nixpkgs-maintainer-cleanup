use nixpkgs_maintainer_cleanup::preview_source;

#[test]
fn removes_only_the_exact_direct_member() {
    let input = "{ lib, stdenv }: stdenv.mkDerivation { meta = { maintainers = [lib.maintainers.alice]; }; }";
    let result = preview_source(input, "alice").unwrap();
    assert_eq!(
        result.source,
        input.replace("[lib.maintainers.alice]", "[]")
    );
    assert!(result.manual_review.is_empty());

    let absent = preview_source(input, "nobody").unwrap();
    assert_eq!(absent.source, input);
    assert!(absent.manual_review.is_empty());
}

#[test]
fn keeps_ambiguous_items_while_removing_a_separate_safe_member() {
    let input = "{ lib, stdenv }: stdenv.mkDerivation { meta.maintainers = [
      lib.maintainers.alice (lookup \"alice\") lib.maintainers.malice
    ]; }";
    let result = preview_source(input, "alice").unwrap();
    assert_eq!(
        result.source,
        input.replacen("lib.maintainers.alice", "", 1)
    );
    assert_eq!(result.manual_review.len(), 2);
}

#[test]
fn leaves_shadowed_or_unproven_bindings_for_review() {
    let cases = [
        (
            "{ lib, stdenv, alice }: stdenv.mkDerivation {",
            "with lib.maintainers; [ alice ]",
            "alice",
        ),
        (
            "{ lib, stdenv }: stdenv.mkDerivation {",
            "with lib.maintainers; [ map ]",
            "map",
        ),
        (
            "{ lib, stdenv }: let lib = {}; in stdenv.mkDerivation {",
            "[ lib.maintainers.alice ]",
            "alice",
        ),
        (
            "{ lib, stdenv }: stdenv.mkDerivation rec { lib = {};",
            "[ lib.maintainers.alice ]",
            "alice",
        ),
        (
            "{ stdenv }: stdenv.mkDerivation {",
            "[ lib.maintainers.alice ]",
            "alice",
        ),
    ];
    for (prefix, value, handle) in cases {
        let input = format!("{prefix} meta.maintainers = {value}; }}");
        let result = preview_source(&input, handle).unwrap();
        assert_eq!(result.source, input);
        assert_eq!(result.manual_review.len(), 1, "{input}");
    }
}

#[test]
fn keeps_commented_and_unseparated_members_for_review() {
    for items in [
        "# owner\n alice bob",
        "bob alice # owner\n",
        "(/* owner */ alice)",
        "bob(alice)carol",
    ] {
        let input = format!("{{ lib, stdenv }}: stdenv.mkDerivation {{ meta.maintainers = with lib.maintainers; [ {items} ]; }}");
        let result = preview_source(&input, "alice").unwrap();
        assert_eq!(result.source, input);
        assert_eq!(result.manual_review.len(), 1, "{items}");
    }
}

#[test]
fn rejects_invalid_input() {
    assert!(preview_source("{", "alice").is_err());
    assert!(preview_source("{}", "  ").is_err());
}
