//! Nix package metadata and maintainer-reference detection.

use rnix::ast::{self, HasEntry};
use rowan::ast::AstNode;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FindingKind {
    /// `lib.maintainers.<handle>` inside a literal list.
    Direct,
    /// `<handle>` inside `with lib.maintainers; [ ... ]`.
    Scoped,
    /// The target text appears in a maintainers expression that Phase 1 does
    /// not attempt to interpret.
    ManualReview,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub line: usize,
    pub expression: String,
    pub kind: FindingKind,
}

pub(crate) fn attr_name(attr: ast::Attr) -> Option<String> {
    match attr {
        ast::Attr::Ident(name) => Some(name.syntax().text().to_string()),
        ast::Attr::Str(string) => {
            let text = string.syntax().text().to_string();
            let body = text.strip_prefix('"')?.strip_suffix('"')?;
            if body.contains("${") || body.contains('\\') {
                None
            } else {
                Some(body.to_string())
            }
        }
        ast::Attr::Dynamic(_) => None,
    }
}

fn attr_path(path: ast::Attrpath) -> Option<Vec<String>> {
    path.attrs().map(attr_name).collect()
}

pub(crate) fn unparen(mut expr: ast::Expr) -> ast::Expr {
    loop {
        match &expr {
            ast::Expr::Paren(paren) => match paren.expr() {
                Some(inner) => expr = inner,
                None => return expr,
            },
            _ => return expr,
        }
    }
}

fn static_selection(expr: ast::Expr) -> Option<Vec<String>> {
    match unparen(expr) {
        ast::Expr::Ident(name) => Some(vec![name.syntax().text().to_string()]),
        ast::Expr::Select(select) if select.default_expr().is_none() => {
            let mut prefix = static_selection(select.expr()?)?;
            prefix.extend(attr_path(select.attrpath()?)?);
            Some(prefix)
        }
        _ => None,
    }
}

fn line_number(source: &str, offset: usize) -> usize {
    source.as_bytes()[..offset]
        .iter()
        .filter(|byte| **byte == b'\n')
        .count()
        + 1
}

fn start_offset(node: &rnix::SyntaxNode) -> usize {
    u32::from(node.text_range().start()) as usize
}

fn scan_list(
    source: &str,
    list: ast::List,
    handle: &str,
    scoped: bool,
    findings: &mut Vec<Finding>,
    classify: &mut impl FnMut(&ast::Expr, FindingKind) -> FindingKind,
) {
    for item in list.items() {
        let text = item.syntax().text().to_string();
        let line = line_number(source, start_offset(item.syntax()));

        if scoped {
            if let ast::Expr::Ident(ident) = unparen(item.clone()) {
                if ident.syntax().text().to_string() == handle {
                    findings.push(Finding {
                        line,
                        expression: text,
                        kind: classify(&item, FindingKind::Scoped),
                    });
                    continue;
                }
            }
        }

        if let Some(path) = static_selection(item.clone()) {
            if path.len() == 3 && path[0] == "lib" && path[1] == "maintainers" && path[2] == handle
            {
                findings.push(Finding {
                    line,
                    expression: text,
                    kind: classify(&item, FindingKind::Direct),
                });
                continue;
            }
        }

        if text.contains(handle) {
            findings.push(Finding {
                line,
                expression: text,
                kind: FindingKind::ManualReview,
            });
        }
    }
}

fn has_path(binding: &ast::AttrpathValue, names: &[&str]) -> bool {
    binding
        .attrpath()
        .and_then(attr_path)
        .is_some_and(|path| path == names)
}

// Match the entire builder path. The first component must also be a required
// package argument before preview will trust it for editing.
pub(crate) fn package_builder(call: &ast::Apply) -> Option<String> {
    let path = static_selection(call.lambda()?)?;
    let parts: Vec<_> = path.iter().map(String::as_str).collect();
    match parts.as_slice() {
        ["stdenv" | "stdenvNoCC", "mkDerivation"]
        | ["rustPlatform", "buildRustPackage"]
        | ["buildPythonPackage"
        | "buildPythonApplication"
        | "buildGoModule"
        | "buildNpmPackage"
        | "buildDunePackage"
        | "buildDotnetModule"]
        | ["python3Packages" | "pythonPackages", "buildPythonApplication" | "buildPythonPackage"]
        | ["python3" | "python", "pkgs", "buildPythonApplication" | "buildPythonPackage"] => {
            Some(path[0].clone())
        }
        _ => None,
    }
}

pub(crate) fn package_set(call: &ast::Apply) -> Option<ast::AttrSet> {
    let argument = unparen(call.argument()?);
    let body = match argument {
        ast::Expr::Lambda(function) => unparen(function.body()?),
        other => other,
    };
    match body {
        ast::Expr::AttrSet(set) => Some(set),
        _ => None,
    }
}

fn package_maintainer_bindings(root: ast::Root) -> Vec<ast::AttrpathValue> {
    let mut bindings = Vec::new();
    for call in root.syntax().descendants().filter_map(ast::Apply::cast) {
        if package_builder(&call).is_none() {
            continue;
        }
        let Some(package) = package_set(&call) else {
            continue;
        };
        for binding in package.attrpath_values() {
            if has_path(&binding, &["meta", "maintainers"]) {
                bindings.push(binding);
            } else if has_path(&binding, &["meta"]) {
                if let Some(ast::Expr::AttrSet(meta)) = binding.value().map(unparen) {
                    bindings.extend(
                        meta.attrpath_values()
                            .filter(|field| has_path(field, &["maintainers"])),
                    );
                }
            }
        }
    }
    // A nested derivation can precede its enclosing package's meta binding.
    bindings.sort_by_key(|binding| start_offset(binding.syntax()));
    bindings
}

/// Validate a handle before scanning a file or checkout.
pub fn validate_handle(handle: &str) -> Result<(), String> {
    if handle.trim().is_empty() {
        return Err("Maintainer handle must not be empty".to_string());
    }
    Ok(())
}

/// Scan maintainer fields in literal sets passed to recognized package builders.
///
/// Phase 1 recognizes two explicit forms and reports other matching forms for
/// manual review. It never changes the input source.
pub fn scan_source(source: &str, handle: &str) -> Result<Vec<Finding>, String> {
    scan_with(source, handle, |_, kind| kind)
}

pub(crate) fn scan_with(
    source: &str,
    handle: &str,
    mut classify: impl FnMut(&ast::Expr, FindingKind) -> FindingKind,
) -> Result<Vec<Finding>, String> {
    validate_handle(handle)?;

    let parsed = rnix::Root::parse(source);
    if !parsed.errors().is_empty() {
        return Err(format!("Nix parse error: {:?}", parsed.errors()));
    }

    let mut findings = Vec::new();

    for binding in package_maintainer_bindings(parsed.tree()) {
        let Some(value) = binding.value() else {
            continue;
        };
        let binding_line = line_number(source, start_offset(binding.syntax()));
        let value_text = value.syntax().text().to_string();

        match unparen(value) {
            ast::Expr::List(list) => {
                scan_list(source, list, handle, false, &mut findings, &mut classify);
            }
            ast::Expr::With(with_expr) => {
                let namespace_is_maintainers = with_expr
                    .namespace()
                    .and_then(static_selection)
                    .is_some_and(|path| {
                        path.len() == 2 && path[0] == "lib" && path[1] == "maintainers"
                    });

                if namespace_is_maintainers {
                    match with_expr.body().map(unparen) {
                        Some(ast::Expr::List(list)) => {
                            scan_list(source, list, handle, true, &mut findings, &mut classify);
                        }
                        _ if value_text.contains(handle) => findings.push(Finding {
                            line: binding_line,
                            expression: value_text,
                            kind: FindingKind::ManualReview,
                        }),
                        _ => {}
                    }
                } else if value_text.contains(handle) {
                    findings.push(Finding {
                        line: binding_line,
                        expression: value_text,
                        kind: FindingKind::ManualReview,
                    });
                }
            }
            _ if value_text.contains(handle) => findings.push(Finding {
                line: binding_line,
                expression: value_text,
                kind: FindingKind::ManualReview,
            }),
            _ => {}
        }
    }

    Ok(findings)
}
