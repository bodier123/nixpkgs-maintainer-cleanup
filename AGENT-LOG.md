# Agent Log

| Date | Issue | What the coding agent did | What still needs human checking |
|---|---|---|---|
| 2026-10-05 | #1 | Drafted the Phase 1 repository structure and a small `rnix` read-only scanner for explicit maintainer references. | Run `cargo test` locally, inspect the diff, and verify the demo output before presenting it. |
| 2026-10-05 | #1 | Ran `cargo test` with Rust 1.85.1 (4/4 tests pass) and ran the demo; fixed the README's sample output line number, documented the Rust version requirement and known limitations, and cleaned up `.gitignore`. | Re-run `cargo test` on the development machine if the toolchain differs. |
| 2026-12-09 | #3 | Added a package-context fixture. Before the fix, the new test reported seven findings for one expected. Restricted scanning to metadata on literal `stdenv.mkDerivation` arguments and updated the README. With Rust 1.85.1, all five tests passed and the sandbox demo reported only line 7. | Bodie confirmed the regression test failed before the fix, ran `cargo test --locked` and confirmed all five tests passed afterward, and reviewed the package metadata and passthru handling. |
| 2026-12-09 | #5 | Added the single-file removal preview. Both CLI regression tests failed on the original CLI. With the implementation, all 12 tests passed, including exact fixture output, repeat preview, and manual-review cases. | Bodie confirmed both CLI tests failed before implementation, ran `cargo test --locked` and confirmed all 12 passed afterward, matched the preview to the fixture byte for byte with `cmp`, and reviewed the source changes. |

The repository does not treat agent output as verified simply because it was generated. Build and test results should only be added here after they are reproduced locally.
