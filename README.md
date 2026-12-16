# Nixpkgs Maintainer Cleanup

This Rust CLI finds a maintainer in Nixpkgs package metadata, previews individual deletions and can apply them to a clean Git checkout. It leaves the maintainer registry and decisions about replacement maintainers to the contributor.

## Research question

How many removals from real Nixpkgs patches can a syntax-aware editor handle while preserving the surrounding source and the other maintainers?

## Current status

Across five upstream pull requests, the first checkout editor proposed **1 of 67** expected removals. The updated editor removed **55 of 67 (82.1%)**, flagged one for review and missed eleven. A second dry run can report zero proposals while a package still lists the maintainer.

## Project guide

| Task | Start here |
|---|---|
| Try the four CLI modes on a disposable clone | [docs/DEMO.md](docs/DEMO.md) |
| Trace a name from the parser to a file edit | [docs/DESIGN.md](docs/DESIGN.md) links functions to tests and examples |
| Find what changed and how it was checked | [docs/ISSUES.md](docs/ISSUES.md) maps issues to commits and PRs. [AGENT-LOG.md](AGENT-LOG.md) records agent work and human checks. |
| Reproduce the measurements | [Original experiment](docs/EVALUATION.md), [five-PR replay](docs/PACKAGE-COVERAGE.md) and [per-package data](docs/package-coverage.tsv) |
| Follow the five phases | [docs/MILESTONES.md](docs/MILESTONES.md), [initial scope](notes/2026-10-05-initial-scope.md) and [project wiki](https://github.com/bodier123/nixpkgs-maintainer-cleanup/wiki) |
| Find the LaTeX report | The write-up in [paper/](paper/) is in progress under [#16](https://github.com/bodier123/nixpkgs-maintainer-cleanup/issues/16). |

## Why not use search/replace?

A maintainer name can appear in comments, strings, local variables, generated expressions, or unrelated attributes. Plain text replacement cannot reliably tell those apart from an actual maintainer list entry.

In a supported package, the editor can select Alice's entry from a literal list.

```nix
meta.maintainers = [
  lib.maintainers.alice
  lib.maintainers.bob
];
```

In a computed expression the function determines who belongs to the list.

```nix
meta.maintainers = makeMaintainers alice;
```

The editor leaves the function call intact and reports the match for review.

## Running the scanner

Use Git and Rust/Cargo 1.77 or newer. Run the commands from the project root.

```bash
cargo run --locked -- alice sandbox/rnix-parse/example.nix
```

The scanner reports one direct reference.

```text
line 7: direct reference: lib.maintainers.alice
```

The other two examples are under `passthru` and are ignored. To see a scoped or manual-review finding in package metadata, run the same command with `tests/fixtures/scoped.nix` or `tests/fixtures/computed.nix`.

Run the regression tests with the locked dependency versions.

```bash
cargo test --locked
```

## Previewing a removal

```bash
cargo run --locked --quiet -- --preview alice tests/fixtures/preview/before.nix
```

Stdout contains the complete proposed Nix source. Manual-review findings go to stderr with line numbers from the input. On a parse error the CLI exits with status 2. You can compare stdout byte for byte with `tests/fixtures/preview/after.nix`.

The preview recognizes `stdenv.mkDerivation`, `stdenvNoCC.mkDerivation`, `rustPlatform.buildRustPackage`, and the Go, Python, npm, Dune, and .NET builders listed in [the scanner](src/scan.rs). It accepts a literal package set or a one-argument function returning one. The file's package function must return the builder call and take both `lib` and the builder's first path component as required arguments. This assumes their conventional Nixpkgs meanings.

A surrounding `let` or recursive set can introduce local names. A binding that could change the meaning of `lib`, the builder, or a scoped bare handle sends the item to manual review. This includes ambiguous dynamic bindings, shadowing callback arguments, aliased package parameters, and bare names that collide with known Nix globals.

Each deletion covers exactly one list item. This preserves surrounding spaces, line breaks, and comments, even if removing a whole line's item leaves a blank line. An item containing or next to a comment, or touching a neighboring item without whitespace, stays for review. The tool reparses the edited source before printing it.

## Dry-running a checkout

```bash
cargo run --locked --quiet -- --dry-run alice /path/to/nixpkgs
```

The path can be the checkout root or a directory inside it. Git supplies the tracked regular `.nix` paths, and the tool reads their current working-tree contents, including local edits. Untracked files, tracked symlinks, and submodules are skipped. The command leaves the working tree and index untouched.

Stdout lists each proposed removal and manual-review finding with a repository-relative path and original line number. Use `--preview` on an individual file to see its complete proposed source. To try the dry run against this project's fixtures, use `.` as the checkout path.

A completed scan exits with status 0, including when it finds items for manual review. If a tracked candidate is missing, unreadable, conflicted, reached through a symlink, or cannot be parsed, the command identifies it on stderr, continues with the remaining files, and exits with status 2. The final file count includes successfully scanned files.

## Applying the checkout preview

```bash
cargo run --locked --quiet -- --dry-run alice /path/to/nixpkgs
cargo run --locked --quiet -- --apply alice /path/to/nixpkgs
git -C /path/to/nixpkgs diff
```

Apply requires a clean checkout, including the index, working tree, and nonignored untracked files. It refuses index entries marked assume-unchanged or skip-worktree because Git can hide local edits on those paths. Ignored files are outside the inventory.

Apply scans the entire checkout with the same rules as dry run. An incomplete scan stops the operation before any package file is written. Manual-review findings stay in the source. Only files with proposed removals are replaced, preserving their permission bits. The edits appear as unstaged changes for inspection with `git diff`. Run dry run again to check that it proposes zero further removals. To repeat apply, first return to a clean checkout.

Apply prepares replacements and backups for changed files in `.nixpkgs-maintainer-cleanup.apply/` at the checkout root. It rechecks each file's original bytes before replacing it by rename. If a write fails, the command attempts to restore earlier replacements and reports any backups needed for recovery. The renames require the targets to be on the checkout root's filesystem. A process or machine crash can interrupt a multi-file apply.

The [original evaluation and demo](docs/EVALUATION.md) pins the historical CLI. The [five-PR comparison](docs/PACKAGE-COVERAGE.md) covers the updated implementation.

## Known limitations

- Manual-review matching is a plain substring check, so searching for `alice` also flags `lib.maintainers.malice`. These cases are only reported, never acted on.
- Package recognition is syntactic. Unlisted builders, shared or computed metadata, and computed package arguments can produce no finding. A zero-removal run can still leave real memberships behind. Before finishing a cleanup, search the checkout for remaining literal mentions, for example with `git grep -n -F -e 'alice' -- '*.nix'`, and inspect them in context.

## Prototype provenance

Before formalizing this Senior Design repository, the broader idea was explored in a separate experimental prototype. This course repository starts deliberately smaller so each component can be rebuilt, reviewed, tested, and explained as the semester progresses.
