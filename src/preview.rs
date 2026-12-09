//! A single-file preview. Only the selected list items' own bytes are removed.

use crate::scan::{
    attr_name, package_builder, package_set, scan_with, unparen, Finding, FindingKind,
};
use rnix::{
    ast::{self, HasEntry},
    SyntaxKind::*,
};
use rowan::{ast::AstNode, Direction};

pub struct RemovalPreview {
    pub source: String,
    pub removals: Vec<Finding>,
    pub manual_review: Vec<Finding>,
}

// Let bindings and recursive sets introduce the first component of each
// attribute path into lexical scope. An unknown name cannot be ruled out.
fn scope_shadows(scope: &impl HasEntry, protected: &[&str]) -> bool {
    let conflicts = |attr| match attr_name(attr) {
        Some(name) => protected.contains(&name.as_str()) || name == "__overrides",
        None => true,
    };
    scope.entries().any(|entry| match entry {
        ast::Entry::Inherit(inherit) => inherit.attrs().any(conflicts),
        ast::Entry::AttrpathValue(binding) => binding
            .attrpath()
            .and_then(|path| path.attrs().next())
            .map_or(true, conflicts),
    })
}

// Nix can merge a literal meta set with sibling meta.* definitions. The
// resulting recursive scope then includes names from both source locations.
fn split_metadata(package: &ast::AttrSet) -> bool {
    let mut pieces = 0;
    let mut whole_set = false;
    for field in package.attrpath_values() {
        if let Some(path) = field.attrpath() {
            let mut attrs = path.attrs();
            if attrs
                .next()
                .and_then(attr_name)
                .is_some_and(|name| name != "meta")
            {
                continue;
            }
            pieces += 1;
            whole_set |= attrs.next().is_none();
        }
    }
    pieces > 1 && whole_set
}

fn trusted_package_scope(item: &ast::Expr, bare: Option<&str>) -> Option<()> {
    let node = item.syntax();
    let call = node.ancestors().find_map(ast::Apply::cast)?;
    let builder = package_builder(&call)?;
    if split_metadata(&package_set(&call)?) {
        return None;
    }
    let mut protected = vec!["lib", builder.as_str()];
    protected.extend(bare);

    let root = ast::Root::cast(node.ancestors().last()?)?;
    let ast::Expr::Lambda(function) = unparen(root.expr()?) else {
        return None;
    };
    let ast::Param::Pattern(pattern) = function.param()? else {
        return None;
    };
    if pattern.pat_bind().is_some() {
        return None;
    }
    let mut has_lib = false;
    let mut has_builder = false;
    for entry in pattern.pat_entries() {
        let name = entry.ident()?.to_string();
        if bare == Some(name.as_str()) {
            return None;
        }
        if entry.question_token().is_none() {
            has_lib |= name == "lib";
            has_builder |= name == builder;
        }
    }
    if !has_lib || !has_builder {
        return None;
    }

    // Only the returned package is editable, including through disjoint lets.
    let mut body = unparen(function.body()?);
    while let ast::Expr::LetIn(bindings) = body {
        if scope_shadows(&bindings, &protected) {
            return None;
        }
        body = unparen(bindings.body()?);
    }
    if body != ast::Expr::Apply(call.clone()) {
        return None;
    }

    for expr in node
        .ancestors()
        .take_while(|n| n != call.syntax())
        .filter_map(ast::Expr::cast)
    {
        match expr {
            ast::Expr::AttrSet(set)
                if set.rec_token().is_some() && scope_shadows(&set, &protected) =>
            {
                return None
            }
            ast::Expr::Lambda(callback) => {
                let ast::Param::IdentParam(param) = callback.param()? else {
                    return None;
                };
                if protected.contains(&param.ident()?.to_string().as_str()) {
                    return None;
                }
            }
            _ => {}
        }
    }
    Some(())
}

fn scope_is_clear(item: &ast::Expr, handle: &str, bare: bool) -> bool {
    // Nix's global names can take precedence over names introduced by 'with'.
    let global = handle.starts_with("__")
        || matches!(
            handle,
            "abort"
                | "baseNameOf"
                | "break"
                | "builtins"
                | "derivation"
                | "derivationStrict"
                | "dirOf"
                | "false"
                | "fetchGit"
                | "fetchMercurial"
                | "fetchTarball"
                | "fetchTree"
                | "fromTOML"
                | "import"
                | "isNull"
                | "map"
                | "null"
                | "placeholder"
                | "removeAttrs"
                | "scopedImport"
                | "throw"
                | "toString"
                | "true"
        );
    !(bare && global) && trusted_package_scope(item, bare.then_some(handle)).is_some()
}

fn can_delete_item(node: &rnix::SyntaxNode) -> bool {
    if node
        .descendants_with_tokens()
        .any(|part| part.kind() == TOKEN_COMMENT)
    {
        return false;
    }
    // Avoid joining adjacent tokens or leaving a comment with a different item.
    [Direction::Prev, Direction::Next]
        .into_iter()
        .all(|direction| {
            let mut neighbors = node.siblings_with_tokens(direction).skip(1);
            match neighbors.next().map(|part| part.kind()) {
                Some(TOKEN_L_BRACK | TOKEN_R_BRACK) => true,
                Some(TOKEN_WHITESPACE) => neighbors
                    .find(|p| p.kind() != TOKEN_WHITESPACE)
                    .is_some_and(|p| p.kind() != TOKEN_COMMENT),
                _ => false,
            }
        })
}

/// Return proposed Nix source and the findings left for manual review.
pub fn preview_source(source: &str, handle: &str) -> Result<RemovalPreview, String> {
    let mut removals = Vec::new();
    let findings = scan_with(source, handle, |item, kind| {
        if scope_is_clear(item, handle, kind == FindingKind::Scoped)
            && can_delete_item(item.syntax())
        {
            removals.push(item.syntax().text_range());
            kind
        } else {
            FindingKind::ManualReview
        }
    })?;
    let mut proposed = source.to_owned();
    for range in removals.into_iter().rev() {
        proposed.replace_range(std::ops::Range::<usize>::from(range), "");
    }
    if proposed != source {
        let parsed = rnix::Root::parse(&proposed);
        if !parsed.errors().is_empty() {
            return Err(format!("Cannot preview invalid Nix: {:?}", parsed.errors()));
        }
    }
    let (manual_review, removals) = findings
        .into_iter()
        .partition(|finding| finding.kind == FindingKind::ManualReview);
    Ok(RemovalPreview {
        source: proposed,
        removals,
        manual_review,
    })
}
