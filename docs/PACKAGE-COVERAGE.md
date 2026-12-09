# Maintainer removal across five upstream PRs

On 2026-12-09 the updated CLI automatically removed **55 of 67 package memberships (82.1%)**, up from **1 of 67 (1.5%)**. One membership went to manual review and eleven produced no finding. Every automatic edit removed the intended member and preserved every other byte. The [original evaluation](EVALUATION.md) remains the baseline.

## Comparison with the human patches

The comparison set was fixed before implementation. It comprises the original `twey` PR and four other merged, non-backport PRs titled “maintainers: remove …”. The original PR guided development. On the other four together, automatic coverage rose from **1/43 to 32/43 (74.4%)**. These are five cases from one period. The two largest supply 59 of the 67 memberships.

| Upstream removal | Regular Nix files scanned | Memberships | Baseline auto / review / missed | Updated auto / review / missed |
|---|---:|---:|---:|---:|
| [#594668, twey](https://github.com/NixOS/nixpkgs/pull/594668) | 45,632 | 24 | 0 / 2 / 22 | 23 / 1 / 0 |
| [#594451, sugar700](https://github.com/NixOS/nixpkgs/pull/594451) | 45,726 | 2 | 0 / 0 / 2 | 1 / 0 / 1 |
| [#591423, byteflavour](https://github.com/NixOS/nixpkgs/pull/591423) | 45,613 | 2 | 0 / 0 / 2 | 2 / 0 / 0 |
| [#585140, matteopacini](https://github.com/NixOS/nixpkgs/pull/585140) | 45,326 | 35 | 1 / 3 / 31 | 25 / 0 / 10 |
| [#584338, bhankas](https://github.com/NixOS/nixpkgs/pull/584338) | 45,377 | 4 | 0 / 0 / 4 | 4 / 0 / 0 |
| **Total** | | **67** | **1 / 5 / 61** | **55 / 1 / 11** |

Each expected member was identified from the human diff under `pkgs/` at the PR's parent. The [case data](package-coverage.tsv) give its original path, line, exact member text, exported package attribute, and both CLI outcomes. The denominator excludes registry entries, NixOS modules and tests, and changes to other maintainers. It includes `glas`, whose package file upstream deleted entirely. The CLI removed its membership and kept the package. Counting only memberships in surviving files gives **54/66** automatic removals.

## Verification

- Ran both release binaries on each full, clean parent checkout. Neither dry run changed the checkout. There were zero automatic edits and zero review findings outside the labeled memberships.
- Applied the updated CLI on each checkout. The changed paths matched the proposals. For every changed file, removing only the labeled token from the parent line reproduced the applied bytes exactly. The index stayed clean and all five repeat dry runs proposed zero removals. Deleting only the list item leaves indentation behind when it occupied its own line. Git flagged one whitespace-only line in each of 23 edited files.
- Parsed all 55 edited files with Nix 2.24.14. Separately imported the real Nixpkgs package sets before and after apply and evaluated the exported packages' `meta.maintainers`. For each edited membership the new list equaled the original with only the registry object for the target filtered out. For the twelve unedited memberships the lists stayed identical. All 67 were observable on at least one of `x86_64-linux` and `aarch64-darwin`. This checks metadata without building the packages.

## What determines coverage

The original scanner required a literal set passed to `stdenv.mkDerivation`. Real packages also use builder families and pass a function returning the set. The new rules accept these forms when the package function supplies the conventional builder and `lib` arguments and intervening scopes leave those bindings intact. In `glfw3`, for example, the surrounding `let` only binds unrelated names, so the item can be removed. In `libbacktrace`, the `let` rebinds `stdenv`, so the item stays for review.

The eleven misses include six unlisted builder paths (two VS Code extensions, two Home Assistant components, Maven, and LLVM's stdenv) and five computed or shared metadata cases (`snes9x`, `spotify`, `gdevelop`, `proxyman`, and `upscayl`). The tool does not follow arbitrary aliases or evaluate package code while editing. The absence of an incorrect edit in this sample gives no guarantee about other revisions or callers that pass nonstandard package arguments.

## Replay

Use Bash, Git, and Cargo from the project root. The historical binary is pinned. For the updated binary, the measured Git blob IDs for `src/scan.rs` and `src/preview.rs` are `2903a001d3d9371fc654588ea11e1950348ffc76` and `e1dbb1c99faaef6b04631399a39176f7f78720c8`. The recorded toolchain was Rust 1.85.1.

```bash
set -eu
lab=$(mktemp -d)
git clone -q . "$lab/old"
git -C "$lab/old" checkout -q --detach 2f989d39beb99e554c9198dbfd48432a3f9dc3b1
cargo build --release --locked --manifest-path "$lab/old/Cargo.toml" --target-dir "$lab/old-build"
cargo build --release --locked --target-dir "$lab/new-build"
old="$lab/old-build/release/nixpkgs-maintainer-cleanup"
new="$lab/new-build/release/nixpkgs-maintainer-cleanup"

while read -r pr handle commits head; do
  tree="$lab/$pr"
  git init -q "$tree"
  git -C "$tree" fetch -q --depth=3 --no-tags https://github.com/NixOS/nixpkgs.git "$head"
  git -C "$tree" checkout -q --detach "$head~$commits"
  git -C "$tree" diff HEAD "$head" -- pkgs > "$lab/$pr-human.diff"
  "$old" --dry-run "$handle" "$tree" > "$lab/$pr-old.txt"
  "$new" --dry-run "$handle" "$tree" > "$lab/$pr-new.txt"
  test -z "$(git -C "$tree" status --porcelain)"
  "$new" --apply "$handle" "$tree" > "$lab/$pr-apply.txt"
  git -C "$tree" diff > "$lab/$pr-applied.diff"
  git -C "$tree" diff --cached --exit-code
  "$new" --dry-run "$handle" "$tree" > "$lab/$pr-repeat.txt"
  tail -n 1 "$lab/$pr-old.txt" "$lab/$pr-new.txt" "$lab/$pr-repeat.txt"
done <<'CASES'
594668 twey 1 d02bcb2965c8354d96d8d4f8d1b1b0fd49ba0738
594451 sugar700 1 6f6dbe9a6e622e9d5a09712f3ca6bfd573ac0c51
591423 byteflavour 1 395bb5ec3aea521fa9bff963d53f08a6cbe33719
585140 matteopacini 1 e01f1c11a7d8c0664b1f4f7895ebc733db95bb6c
584338 bhankas 2 5fc035820988e88936e37130b5082150d228153b
CASES
```

For an independent metadata check, run this in the same shell with Nix installed. It checks an edited package against the actual registry entry on its parent.

```bash
git -C "$lab/594668" worktree add -q --detach "$lab/before" HEAD
nix-instantiate --eval --strict --expr "
  let
    load = path: import path { system = \"x86_64-linux\"; };
    before = load $lab/before;
    after = load $lab/594668;
    original = before.glfw3.meta.maintainers;
    target = before.lib.maintainers.twey;
  in assert builtins.elem target original;
     after.glfw3.meta.maintainers == builtins.filter (m: m != target) original
"
```
