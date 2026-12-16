# Project milestones

Retrospective written December 12, 2026. The [original plan](https://github.com/bodier123/nixpkgs-maintainer-cleanup/blob/phase1-checkpoint/docs/MILESTONES.md) groups the work into five phases. Dates below identify recorded work. Several phases share a date because their changes landed on the same day.

| Phase | Work and evidence |
|---|---|
| Phase 1 — Scope and parser prototype | 2026-10-05 · #1. The [scope note](../notes/2026-10-05-initial-scope.md) set the read-only boundary. The [parser experiment](../sandbox/rnix-parse/README.md) distinguished three forms. On 2026-12-08 PR #2 added handle validation. |
| Phase 2 — Safe rewrite engine | 2026-12-09 · #3 and #5. Select package metadata, then preview individual byte-range deletions. [Preview tests](../tests/preview.rs) check exact output and repeatability. |
| Phase 3 — Repository integration | 2026-12-09 · #7 and #9. Inspect Git-tracked Nix files, then apply only after a complete scan of a clean checkout. [Checkout tests](../tests/checkout.rs) exercise the failure paths. |
| Phase 4 — Validation and measurement | 2026-12-09 · #11 and #13. The [first upstream case](EVALUATION.md) exposed missed builders. [Package-form tests](../tests/package_forms.rs) cover the broader rules and unsafe bindings. |
| Phase 5 — Evaluation and write-up | 2026-12-09 · #13. The [five-PR comparison](PACKAGE-COVERAGE.md) records the coverage gain and remaining misses. On 2026-12-12 work continued on the repository documentation (#15) and paper (#16). |

See [the issue history](ISSUES.md) for commits and checks. The [wiki log](https://github.com/bodier123/nixpkgs-maintainer-cleanup/wiki/Log) is a December 9 retrospective. The [reading notes](https://github.com/bodier123/nixpkgs-maintainer-cleanup/wiki/Reading) connect the Rust and Nix references to the implementation.
