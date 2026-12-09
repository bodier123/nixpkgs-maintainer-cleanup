# Nixpkgs Maintainer Cleanup

Senior Design project: a conservative source-analysis and rewriting tool for routine Nixpkgs maintainer cleanup.

## Research question

Can a syntax-aware tool automate routine Nixpkgs maintainer cleanup while refusing cases where an automatic edit would be ambiguous or unsafe?

## Current status

The current prototype can:

- parse a Nix source file with `rnix`;
- find package maintainer lists in literal sets and `finalAttrs: { ... }` callbacks passed to recognized Nixpkgs builders;
- recognize explicit `lib.maintainers.<handle>` references;
- recognize the common `with lib.maintainers; [ ... ]` form;
- report computed or ambiguous maintainer expressions for manual review;
- preview single-file removals on stdout;
- report proposed removals and manual-review findings across a Git checkout with a read-only dry run;
- apply the previewed removals to a clean checkout with an explicit `--apply`.

On five historical upstream removals, the CLI proposed 55 of 67 package memberships for removal. One went to manual review and 11 were missed. See the [coverage comparison](docs/PACKAGE-COVERAGE.md) for per-PR results and limits.

## Why not use search/replace?

A maintainer name can appear in comments, strings, local variables, generated expressions, or unrelated attributes. Plain text replacement cannot reliably tell those apart from an actual maintainer list entry.

Example that should be easy to recognize:

```nix
maintainers = [
  lib.maintainers.alice
  lib.maintainers.bob
];
```

But this should not be changed automatically without more analysis:

```nix
maintainers = makeMaintainers alice;
```

The design goal is therefore **safe automation, not maximum automation**.

## Running the scanner

Prerequisites: Rust/Cargo 1.77 or newer (required by the `rowan` dependency) and Git.

```bash
cargo run -- alice sandbox/rnix-parse/example.nix
```

Expected output:

```text
line 7: direct reference: lib.maintainers.alice
```

The other two examples are under `passthru` and are ignored. To see a scoped or manual-review finding in package metadata, run the same command with `tests/fixtures/scoped.nix` or `tests/fixtures/computed.nix`.

Run tests with:

```bash
cargo test
```

## Previewing a removal

```bash
cargo run --quiet -- --preview alice tests/fixtures/preview/before.nix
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

## Semester roadmap

1. **Phase 1 — Scope and parser prototype**: define the problem, establish the repository, parse Nix, identify explicit maintainer references.
2. **Phase 2 — Safe rewrite engine**: restrict recognized contexts and generate lossless source edits.
3. **Phase 3 — Repository integration**: scan a Nixpkgs checkout, use Git-aware file inventory, add dry-run/apply behavior.
4. **Phase 4 — Validation**: fixtures, negative cases, idempotence, parse checks, and semantic checks where possible.
5. **Phase 5 — Evaluation and write-up**: test against representative Nixpkgs cases, measure automatic vs manual-review coverage, document limitations.

See [docs/MILESTONES.md](docs/MILESTONES.md) and [docs/ISSUES.md](docs/ISSUES.md).

## Project layout

- `src/` — Rust scanner, preview, and Git checkout operations.
- `tests/` — small scanner tests and fixture examples.
- `sandbox/` — isolated experiments that are not production project code.
- `notes/` — dated project notes.
- `docs/` — design, milestones, and issue drafts.
- `paper/` — placeholder for the final write-up.
- `AGENT-LOG.md` — coding-agent work and what still needs human verification.

## Prototype provenance

Before formalizing this Senior Design repository, the broader idea was explored in a separate experimental prototype. This course repository starts deliberately smaller so each component can be rebuilt, reviewed, tested, and explained as the semester progresses.
