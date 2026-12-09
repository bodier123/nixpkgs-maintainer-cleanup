# Real Nixpkgs removal and demo

On 2026-12-09 the CLI scanned the full parent checkout of [Nixpkgs PR #594668](https://github.com/NixOS/nixpkgs/pull/594668). The upstream author removed `twey` from 24 package definitions. The CLI automatically removed **0/24**, flagged **2/24** for manual review, and gave **no finding for 22/24**. This measures coverage for one maintainer at one revision. With zero automatic edits in this case, their precision cannot be estimated.

## What the upstream patch establishes

The [upstream commit](https://github.com/NixOS/nixpkgs/commit/d02bcb2965c8354d96d8d4f8d1b1b0fd49ba0738) removed one maintainer-list member per package file. It also changed the maintainer registry and a NixOS test, both outside the CLI's package scope. I counted package list members from that diff before comparing the CLI output. A whole-word source search for `twey` in tracked Nix files on the parent returned the same 26 paths.

| Package form in the parent | Expected removals | CLI outcome |
|---|---:|---|
| Literal `stdenv.mkDerivation` set behind a `let` | 2 | Manual review at `glfw3/package.nix:112` and `libbacktrace/package.nix:100`. The latter rebinds `stdenv`. |
| `stdenv.mkDerivation (finalAttrs: { ... })` | 8 | No finding. The scanner accepts literal set arguments. |
| `buildPythonPackage` | 13 | No finding. This constructor is outside the scanner's supported set. |
| `buildGoModule` | 1 | No finding for `git-lfs`. |

All **45,632** tracked regular Nix files scanned successfully. Apply reported **0 removals in 0 files**. The working tree and index stayed clean, and the repeat dry run returned the same two findings. A user relying only on that report would still need to locate the 22 unreported package entries.

## Reproduce the comparison

Run these blocks in the same Bash session from the project root. The commands create disposable checkouts. The recorded run used Rust 1.85.1 and Git 2.56.1.

```bash
lab=$(mktemp -d)
tool_rev=2f989d39beb99e554c9198dbfd48432a3f9dc3b1
pr=d02bcb2965c8354d96d8d4f8d1b1b0fd49ba0738
parent=332be32d7d0c4a8958a51915e145e99171b16107

git clone -q . "$lab/tool"
git -C "$lab/tool" checkout -q --detach "$tool_rev"
cargo build --locked --release --manifest-path "$lab/tool/Cargo.toml" --target-dir "$lab/build"
cli="$lab/build/release/nixpkgs-maintainer-cleanup"

tree="$lab/nixpkgs"
git init -q "$tree"
git -C "$tree" fetch -q --depth=2 --no-tags https://github.com/NixOS/nixpkgs.git "$pr"
test "$(git -C "$tree" rev-parse "$pr^")" = "$parent"
git -C "$tree" checkout -q --detach "$parent"
git -C "$tree" diff "$parent" "$pr" -- pkgs maintainers nixos/tests/matomo.nix
```

```bash
"$cli" --dry-run twey "$tree" > "$lab/before.txt"
cat "$lab/before.txt"
test -z "$(git -C "$tree" status --porcelain)"
"$cli" --apply twey "$tree"
git -C "$tree" diff --exit-code
git -C "$tree" diff --cached --exit-code
test -z "$(git -C "$tree" status --porcelain)"
"$cli" --dry-run twey "$tree" > "$lab/after.txt"
cmp "$lab/before.txt" "$lab/after.txt"
```

## Show a visible edit in the demo

For a positive control, `glabels-qt` on the same revision has a direct package body and a single explicit maintainer. This is a hypothetical preview on a package outside the PR. The preview deleted only the 31 bytes of `lib.maintainers.matthewcroughan`, preserving the spaces and brackets. A second preview produced identical bytes.

```bash
file="$tree/pkgs/by-name/gl/glabels-qt/package.nix"
"$cli" --preview matthewcroughan "$file" > "$lab/preview.nix"
diff -u "$file" "$lab/preview.nix" || test "$?" -eq 1
sed 's/lib\.maintainers\.matthewcroughan//' "$file" | cmp - "$lab/preview.nix"
"$cli" --preview matthewcroughan "$lab/preview.nix" > "$lab/repeat.nix"
cmp "$lab/preview.nix" "$lab/repeat.nix"
```
