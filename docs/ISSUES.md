# Issue and change history

The [initial issue drafts](https://github.com/bodier123/nixpkgs-maintainer-cleanup/blob/phase1-checkpoint/docs/ISSUES.md) used provisional numbers. The entries below use the GitHub numbers. Test totals describe the suite at each change. [AGENT-LOG.md](../AGENT-LOG.md) separates the agent's runs from the checks reported during review.

## Parser and editing

**[Issue #1][1] · `cfa51ae` · 4 tests.** The [phase1-checkpoint](https://github.com/bodier123/nixpkgs-maintainer-cleanup/tree/phase1-checkpoint) scanner distinguished direct, scoped and computed references. The sandbox returned three findings, including two under `passthru`. The issue was closed on December 9 with a link to the October 5 checkpoint.

**[PR #2][2] · `1c534a6`.** Reject an empty or whitespace-only handle. Every string contains the empty substring, so it would make the fallback text check meaningless. The current [invalid input test](../tests/preview_cases.rs) covers whitespace.

**[Issue #3][3] · [PR #4][4] · `f1b087c` · 5 tests.** [`package_maintainer_bindings`](../src/scan.rs) restricted the scanner to package metadata. Before the fix, the regression fixture yielded seven findings. Afterward [`only_reports_package_metadata`](../tests/scan.rs) found just the scoped member on line 12.

**[Issue #5][5] · [PR #6][6] · `9c46d52` · 12 tests.** Both new CLI tests failed before [`preview_source`](../src/preview.rs) could produce a proposed file. [`preview_is_lossless_and_idempotent`](../tests/preview.rs) compares output bytes against the expected file and checks a second pass.

## Git checkout

**[Issue #7][7] · [PR #8][8] · `15d24cf` · 16 tests.** Four tests failed before [checkout scanning](../src/checkout.rs) was available. [Checkout tests](../tests/checkout.rs) distinguish tracked files from untracked files and links. The dry run proposed six removals and two reviews with unchanged tracked files.

**[Issue #9][9] · [PR #10][10] · `79033bd` · 21 tests.** Five new apply tests failed before implementation. [`write_edits`](../src/checkout/apply.rs) made six removals in four files on a disposable clone. [`apply_leaves_earlier_files_untouched_when_the_scan_is_incomplete`](../tests/checkout.rs) puts an invalid file last to catch an implementation that writes too soon.

## Real packages

**[Issue #11][11] · [PR #12][12] · `82326fc`.** This commit records the [baseline experiment](EVALUATION.md). The binary came from `2f989d3`, the merge of PR #10. On the parent of Nixpkgs PR #594668 it parsed 45,632 files, proposed zero of 24 edits, flagged two memberships and missed 22.

**[Issue #13][13] · [PR #14][14] · `a90b426` · 27 tests.** Five failures exposed missing package forms. A sixth exposed a binding introduced by split metadata. [`package_builder`](../src/scan.rs) recognizes more constructors while [`trusted_package_scope`](../src/preview.rs) checks bindings. [Scope tests](../tests/package_forms.rs) cover both. The revised tool removed 23 of the original 24 memberships and [55 of 67 across five PRs](PACKAGE-COVERAGE.md).

## Documentation and report

[Issue #15][15] covers the project records and [demo](DEMO.md). [Issue #16][16] covers the LaTeX paper and its build. For the full message of a change, run `git show -s --format=fuller a90b426` with the relevant commit ID.

[1]: https://github.com/bodier123/nixpkgs-maintainer-cleanup/issues/1
[2]: https://github.com/bodier123/nixpkgs-maintainer-cleanup/pull/2
[3]: https://github.com/bodier123/nixpkgs-maintainer-cleanup/issues/3
[4]: https://github.com/bodier123/nixpkgs-maintainer-cleanup/pull/4
[5]: https://github.com/bodier123/nixpkgs-maintainer-cleanup/issues/5
[6]: https://github.com/bodier123/nixpkgs-maintainer-cleanup/pull/6
[7]: https://github.com/bodier123/nixpkgs-maintainer-cleanup/issues/7
[8]: https://github.com/bodier123/nixpkgs-maintainer-cleanup/pull/8
[9]: https://github.com/bodier123/nixpkgs-maintainer-cleanup/issues/9
[10]: https://github.com/bodier123/nixpkgs-maintainer-cleanup/pull/10
[11]: https://github.com/bodier123/nixpkgs-maintainer-cleanup/issues/11
[12]: https://github.com/bodier123/nixpkgs-maintainer-cleanup/pull/12
[13]: https://github.com/bodier123/nixpkgs-maintainer-cleanup/issues/13
[14]: https://github.com/bodier123/nixpkgs-maintainer-cleanup/pull/14
[15]: https://github.com/bodier123/nixpkgs-maintainer-cleanup/issues/15
[16]: https://github.com/bodier123/nixpkgs-maintainer-cleanup/issues/16
