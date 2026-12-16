# Maintainer cleanup demo

An 11-minute presentation plan. Run the blocks in one Bash session from the project root. Only the disposable clone receives edits. Use a fresh clone each time.

## Setup before presenting

```bash
lab=$(mktemp -d)
demo="$lab/checkout"
git clone --quiet . "$demo"
cargo build --quiet --locked --target-dir "$lab/build"
cli="$lab/build/debug/nixpkgs-maintainer-cleanup"
```

## Minutes 0–2 · Find the membership

```bash
cat "$demo/sandbox/rnix-parse/example.nix"
"$cli" alice "$demo/sandbox/rnix-parse/example.nix"
```

Only line 7 belongs to the package's maintainer list. The two `passthru` examples explain the [original scanner defect](ISSUES.md#parser-and-editing).

## Minutes 2–4 · Preview the exact change

```bash
file="$demo/tests/fixtures/preview/before.nix"
cat "$file"
"$cli" --preview alice "$file" > "$lab/preview.nix"
cat "$lab/preview.nix"
cmp "$lab/preview.nix" "$demo/tests/fixtures/preview/after.nix"
```

Three spellings disappear from the same line. Point out the surviving comment, the description containing `café, alice` and the untouched `passthru` entry. A successful `cmp` prints nothing.

## Minutes 4–6 · Inspect the plan

```bash
"$cli" --dry-run alice "$demo"
git -C "$demo" status --short
```

Expect seven files scanned, seven proposed removals and one manual review. Git should print nothing. The review is `makeMaintainers alice` in `tests/fixtures/computed.nix`. The scanner cannot infer the list that function returns.

Earlier runs at `2f989d3` reported six proposals and two reviews. In `metadata-context.nix` the surrounding `let` binds only `settings`. The revised scope check can rule out shadowing of `lib`, `stdenv` and `alice`, so the entry on line 12 is now eligible.

## Minutes 6–9 · Apply and inspect the diff

```bash
"$cli" --apply alice "$demo"
git -C "$demo" --no-pager diff -- tests/fixtures/preview/before.nix
git -C "$demo" diff --name-only
git -C "$demo" diff --cached --exit-code
"$cli" --dry-run alice "$demo"
```

Seven removals change five files. The index stays clean. The repeat dry run proposes zero removals and still flags the computed expression. A second apply would require a clean checkout.

## Minutes 9–11 · Compare with real Nixpkgs edits

The [baseline](EVALUATION.md) proposed no edits for `twey` across 24 expected memberships. The revised rules removed 23. Across all five PRs, automatic removals rose from 1 to 55 out of 67. Excluding the case that guided development leaves 32 of 43.

Finish with `sugar700`. The tool edited `iocaine` and missed `snes9x`. A second scan proposed nothing even though a membership remained. The [case data](package-coverage.tsv) and [comparison](PACKAGE-COVERAGE.md) show why a reviewer still needs an independent search.

## Nix examples for the demo

The course bundler lists the paths of Nix files but skips their contents.
These examples show the original inputs and the expected preview side by side
with the rest of the project documentation. The tests use the files at the paths below.

### `sandbox/rnix-parse/example.nix`

```nix
{ lib, stdenv }:
stdenv.mkDerivation {
  pname = "phase1-demo";
  version = "0.1";

  meta.maintainers = [
    lib.maintainers.alice
    lib.maintainers.bob
  ];

  passthru.exampleMeta = {
    maintainers = with lib.maintainers; [ alice bob ];
  };

  passthru.computedMeta = {
    maintainers = makeMaintainers alice;
  };
}
```

### `tests/fixtures/computed.nix`

```nix
{ lib, stdenv }:
stdenv.mkDerivation {
  pname = "demo";
  version = "1.0";

  meta.maintainers = makeMaintainers alice;
}
```

### `tests/fixtures/metadata-context.nix`

```nix
{ lib, stdenv, otherBuilder }:
let
  settings.meta.maintainers = [ lib.maintainers.alice ];
in
stdenv.mkDerivation {
  maintainers = [ lib.maintainers.alice ];
  passthru.meta.maintainers = [ lib.maintainers.alice ];
  passthru.example = { maintainers = makeMaintainers alice; };
  passthru.other = otherBuilder { meta.maintainers = [ lib.maintainers.alice ]; };
  meta = {
    nested.maintainers = [ lib.maintainers.alice ];
    maintainers = with lib.maintainers; [ alice bob ];
  };
}
```

### `tests/fixtures/preview/after.nix`

```nix
{ lib, stdenv }:
stdenv.mkDerivation {
  description = "café, alice";
  meta.maintainers = with lib.maintainers; [
    # bob is the primary contact
    bob    carol
  ];
  passthru.maintainers = [ lib.maintainers.alice ];
}
```

### `tests/fixtures/preview/before.nix`

```nix
{ lib, stdenv }:
stdenv.mkDerivation {
  description = "café, alice";
  meta.maintainers = with lib.maintainers; [
    # bob is the primary contact
    bob lib.maintainers.alice (alice) alice carol
  ];
  passthru.maintainers = [ lib.maintainers.alice ];
}
```

### `tests/fixtures/scoped.nix`

```nix
{ lib, stdenv }:
stdenv.mkDerivation {
  pname = "demo";
  version = "1.0";

  meta = {
    maintainers = with lib.maintainers; [ alice bob ];
  };
}
```

### `tests/fixtures/simple.nix`

```nix
{ lib, stdenv }:
stdenv.mkDerivation {
  pname = "demo";
  version = "1.0";

  meta.maintainers = [
    lib.maintainers.alice
    lib.maintainers.bob
  ];
}
```
