# Parsing three uses of the same name

Can `rnix` tell a maintainer reference from a name in an unrelated expression? The [example](example.nix) exposed two different problems. A parser can identify the expression, but the editor still has to check which field owns it.

| Location | Expression | At `phase1-checkpoint` | Current scanner |
|---|---|---|---|
| line 7 in `meta.maintainers` | `lib.maintainers.alice` | Direct | Direct |
| line 12 in `passthru.exampleMeta` | `with lib.maintainers; [ alice bob ]` | Scoped | Ignored |
| line 16 in `passthru.computedMeta` | `makeMaintainers alice` | Manual review | Ignored |

Run `cargo run --locked --quiet -- alice sandbox/rnix-parse/example.nix` from the project root to see the current result. The [historical notes](../../PHASE1-PRESENTATION-NOTES.md) describe the tagged version. The [scanner tests](../../tests/scan.rs) put the scoped and computed forms inside package metadata, where they still produce findings.
