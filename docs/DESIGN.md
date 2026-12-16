# How the editor decides what to remove

In [the preview fixture](../tests/fixtures/preview/before.nix), `alice` appears five times. Only three occurrences are package memberships.

```nix
  description = "café, alice";
  meta.maintainers = with lib.maintainers; [
    # bob is the primary contact
    bob lib.maintainers.alice (alice) alice carol
  ];
  passthru.maintainers = [ lib.maintainers.alice ];
```

The proposed list line is `bob    carol`. Each of the four spaces was already a separator. The description, comment and `passthru` value survive byte for byte.

## From a name to a candidate

[main](../src/main.rs) dispatches to `scan_source`, `preview_source` or `checkout::run`. Scan and preview share `scan_with` in [src/scan.rs](../src/scan.rs). The scanner reports what it recognizes. Preview decides which candidates can be deleted.

1. `rnix` parses the input. A parse error returns a Rust `Err`. A valid file with no findings returns an empty result inside `Ok`. A checkout needs this distinction to know whether every file was inspected.
2. `package_builder` matches the entire builder path. `package_set` accepts a literal set or a function returning one, such as `finalAttrs: { ... }`. `package_maintainer_bindings` selects `meta.maintainers` or the immediate `maintainers` field of a literal `meta` set.
3. `scan_list` recognizes the full selection and, under `with lib.maintainers`, the bare handle. It looks through parentheses but retains the original node. A text match alone can trigger review inside a recognized expression. This is why even `lib.maintainers.malice` can produce a review for `alice`.

The original scanner matched the last field name and picked up unrelated `passthru` lists. [only_reports_package_metadata](../tests/scan.rs) checks the correction against seven plausible matches in [one file](../tests/fixtures/metadata-context.nix).

## Why two identical names can mean different things

```nix
with lib.maintainers; [ alice bob ]
let alice = lib.maintainers.carol; in with lib.maintainers; [ alice bob ]
```

In the second expression the local binding wins. Deleting `alice` would remove Carol. Both lists would still parse, so reparsing alone cannot catch that mistake.

In [src/preview.rs](../src/preview.rs), `trusted_package_scope` checks that the package function requires `lib` and the builder root. It checks the returned builder call and intervening scopes. A bare handle also needs protection from local bindings and global names. `split_metadata` catches a whole `meta` set that a sibling definition could extend. The editor assumes callers give conventional Nixpkgs meanings to the required arguments.

| Outcome | Example from the comparison | Reason |
|---|---|---|
| Remove | `glfw3`, line 112 | The local bindings leave the builder and maintainer lookup intact. |
| Manual review | `libbacktrace`, line 100 | A local binding redefines `stdenv`. The editor found the member but cannot trust the builder. |
| No finding | `snes9x`, line 158 | A `let` constructs the metadata. The scanner never reaches the list. |

See [the scope tests](../tests/package_forms.rs) and [per-package records](package-coverage.tsv). A miss becomes visible only by comparing the report with independent evidence.

## From a candidate to an edit

`can_delete_item` checks for comments inside or adjacent to the item and for safe token boundaries. Deleting `(alice)` from `bob(alice)carol` would produce `bobcarol`. [The boundary tests](../tests/preview_cases.rs) keep those cases for review.

`preview_source` borrows a Rust `&str` and obtains byte ranges from `rowan` syntax nodes. The `é` in `café` takes two UTF-8 bytes, so a character count would give the wrong offset. The editor removes the ranges from an owned `String`, working right to left so each remaining offset stays valid.

Reprinting the entire tree could reformat unrelated code. Deleting just the selected bytes can leave a whitespace-only line, which happened in 23 of 55 files. The preview reparses changed text before returning it. [preview_is_lossless_and_idempotent](../tests/preview.rs) compares the entire output with the expected bytes on both the first and second pass.

## From a preview to disk

[checkout::run](../src/checkout.rs) takes paths from the Git index and reads current working-tree bytes. Both checkout modes run the same preview. Apply recomputes the plan, so a dry run can become stale if files change. A scan error blocks all writes. A review item stays in place while other eligible items can change.

In [src/checkout/apply.rs](../src/checkout/apply.rs), `require_clean` checks Git status and hidden index flags. `write_edits` prepares replacements and backups, then checks each target's bytes again before renaming. If a rename fails, it attempts to restore earlier files in reverse order. A crash can interrupt this sequence. [Checkout tests](../tests/checkout.rs) cover dirty trees, incomplete scans, permissions and an unchanged index.

The CLI never evaluates Nix. The [separate evaluation](PACKAGE-COVERAGE.md#verification) checked both the changed bytes and the resulting maintainer records. An empty repeat scan establishes that the same rules found no further edits. The missed `snes9x` entry shows why a separate search is still useful.
