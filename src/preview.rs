//! A single-file preview. Only the selected list items' own bytes are removed.

use crate::scan::{scan_with, unparen, Finding, FindingKind};
use rnix::{ast, SyntaxKind::*};
use rowan::{ast::AstNode, Direction};

pub struct RemovalPreview {
    pub source: String,
    pub removals: Vec<Finding>,
    pub manual_review: Vec<Finding>,
}

// Require the matched constructor to be the body of a package function.
// Its lib and stdenv arguments are the only bindings this preview trusts.
fn package_parameters(item: &ast::Expr) -> Option<ast::Pattern> {
    let node = item.syntax();
    let root = ast::Root::cast(node.ancestors().last()?)?;
    let ast::Expr::Lambda(function) = unparen(root.expr()?) else {
        return None;
    };
    let ast::Expr::Apply(body) = unparen(function.body()?) else {
        return None;
    };
    if node.ancestors().find_map(ast::Apply::cast) != Some(body)
        || node
            .ancestors()
            .filter_map(ast::AttrSet::cast)
            .any(|set| set.rec_token().is_some())
    {
        return None;
    }
    let ast::Param::Pattern(pattern) = function.param()? else {
        return None;
    };
    Some(pattern)
}

fn scope_is_clear(item: &ast::Expr, handle: &str, bare: bool) -> bool {
    let Some(pattern) = package_parameters(item) else {
        return false;
    };
    if pattern.pat_bind().is_some() {
        return false;
    }
    let mut lib = false;
    let mut stdenv = false;
    for entry in pattern.pat_entries() {
        let Some(name) = entry.ident() else {
            return false;
        };
        let name = name.to_string();
        if bare && name == handle {
            return false;
        }
        match name.as_str() {
            "lib" => lib = entry.question_token().is_none(),
            "stdenv" => stdenv = entry.question_token().is_none(),
            _ => {}
        }
    }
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
    lib && stdenv && !(bare && global)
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
