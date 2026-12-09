use nixpkgs_maintainer_cleanup::{preview_source, scan_source};

#[test]
fn recognizes_package_builders_by_their_entire_attribute_path() {
    for (root, constructor) in [
        ("stdenvNoCC", "stdenvNoCC.mkDerivation"),
        ("buildPythonPackage", "buildPythonPackage"),
        ("buildPythonApplication", "buildPythonApplication"),
        ("python3Packages", "python3Packages.buildPythonApplication"),
        ("python3", "python3.pkgs.buildPythonApplication"),
        ("rustPlatform", "rustPlatform.buildRustPackage"),
        ("buildGoModule", "buildGoModule"),
        ("buildNpmPackage", "buildNpmPackage"),
        ("buildDunePackage", "buildDunePackage"),
        ("buildDotnetModule", "buildDotnetModule"),
    ] {
        let src = format!(
            "{{ lib, {root} }}: {constructor} {{ meta.maintainers = [ lib.maintainers.alice ]; }}"
        );
        assert_eq!(
            scan_source(&src, "alice").unwrap().len(),
            1,
            "{constructor}"
        );
        assert_eq!(
            preview_source(&src, "alice").unwrap().source,
            src.replace("lib.maintainers.alice", ""),
            "{constructor}"
        );
    }
    for constructor in [
        "random",
        "random.buildPythonPackage",
        "python3.\"pkgs.buildPythonApplication\"",
        "(python3.pkgs.buildPythonApplication or random)",
    ] {
        let src = format!("{{ lib, random, python3 }}: {constructor} {{ meta.maintainers = [ lib.maintainers.alice ]; }}");
        assert!(
            scan_source(&src, "alice").unwrap().is_empty(),
            "{constructor}"
        );
    }
}

#[test]
fn follows_final_attrs_to_package_metadata_only() {
    let src = "{ lib, stdenv }: stdenv.mkDerivation (attrs: {
        passthru.meta.maintainers = [ lib.maintainers.alice ];
        meta = { maintainers = with lib.maintainers; [ bob alice carol ]; };
    })";
    let result = preview_source(src, "alice").unwrap();
    assert_eq!(result.source, src.replace("bob alice carol", "bob  carol"));
    assert_eq!(result.removals.len(), 1);
    assert_eq!(
        preview_source(&result.source, "alice").unwrap().source,
        result.source
    );
}

#[test]
fn accepts_let_and_recursive_sets_with_disjoint_bindings() {
    let src = "{ lib, buildPythonPackage }: let version = \"1\"; in let tag = version; in
        buildPythonPackage rec { inherit version; src.rev = tag;
            meta = rec { description = \"alice\"; maintainers = with lib.maintainers; [ alice bob ]; };
        }";
    let result = preview_source(src, "alice").unwrap();
    assert_eq!(result.source, src.replace("[ alice bob ]", "[  bob ]"));
}

#[test]
fn refuses_shadowing_and_unknown_bindings_in_new_forms() {
    for body in [
        "let buildGoModule = x: x; in buildGoModule { FIELD }",
        "let inherit (other) lib; in buildGoModule { FIELD }",
        "let alice.x = 1; in buildGoModule { FIELD }",
        "buildGoModule (lib: { FIELD })",
        "buildGoModule (alice: { FIELD })",
        "buildGoModule ({ x }: { FIELD })",
        "buildGoModule rec { inherit (other) alice; FIELD }",
        "buildGoModule rec { \"lib\".x = 1; FIELD }",
        "buildGoModule rec { ${other} = 1; FIELD }",
        "buildGoModule rec { __overrides = other; FIELD }",
        "let unused = buildGoModule { FIELD }; in other",
        "other { example = buildGoModule { FIELD }; }",
    ] {
        let body = body.replace(
            "FIELD",
            "meta.maintainers = with lib.maintainers; [ alice ];",
        );
        let src = format!("{{ lib, buildGoModule, other }}: {body}");
        let result = preview_source(&src, "alice").unwrap();
        assert_eq!(result.source, src, "{body}");
        assert_eq!(result.manual_review.len(), 1, "{body}");
    }
}

#[test]
fn keeps_untrusted_formals_comments_and_computed_members_for_review() {
    for (params, list) in [
        ("lib, buildGoModule ? (x: x)", "[ alice ]"),
        ("lib ? {}, buildGoModule", "[ alice ]"),
        ("lib, buildGoModule, alice", "[ alice ]"),
        ("lib, buildGoModule", "[ alice # owner\n bob ]"),
        ("lib, buildGoModule", "[ (lookup \"alice\") ]"),
        ("lib, buildGoModule", "makeMaintainers alice"),
    ] {
        let src = format!("{{ {params} }}: buildGoModule (attrs: {{ meta.maintainers = with lib.maintainers; {list}; }})");
        let result = preview_source(&src, "alice").unwrap();
        assert_eq!(result.source, src);
        assert_eq!(result.manual_review.len(), 1, "{src}");
    }
}

#[test]
fn keeps_metadata_whose_lexical_scope_can_be_merged_from_another_binding() {
    for fields in [
        "meta = rec { alice = 1; }; meta.maintainers = with lib.maintainers; [ alice ];",
        "meta = rec { maintainers = with lib.maintainers; [ alice ]; }; meta.alice = 1;",
        "meta = rec { maintainers = with lib.maintainers; [ alice ]; }; ${\"meta\"}.alice = 1;",
    ] {
        let src = format!("{{ lib, buildGoModule }}: buildGoModule {{ {fields} }}");
        let result = preview_source(&src, "alice").unwrap();
        assert_eq!(result.source, src);
        assert_eq!(result.manual_review.len(), 1);
    }
}
