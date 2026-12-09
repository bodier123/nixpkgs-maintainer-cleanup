mod checkout;

use std::{env, fs, path::Path, process::ExitCode};

use nixpkgs_maintainer_cleanup::{preview_source, scan_source, FindingKind};

fn usage() {
    eprintln!("usage: nixpkgs-maintainer-cleanup [--preview] HANDLE FILE.nix");
    eprintln!("       nixpkgs-maintainer-cleanup (--dry-run | --apply) HANDLE CHECKOUT");
}

enum Mode {
    Scan,
    Preview,
    Checkout { apply: bool },
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let (mode, handle, path) = match args.as_slice() {
        [handle, path] if handle != "--preview" && handle != "--dry-run" && handle != "--apply" => {
            (Mode::Scan, handle, path)
        }
        [flag, handle, path] if flag == "--preview" => (Mode::Preview, handle, path),
        [flag, handle, path] if flag == "--dry-run" => {
            (Mode::Checkout { apply: false }, handle, path)
        }
        [flag, handle, path] if flag == "--apply" => (Mode::Checkout { apply: true }, handle, path),
        _ => {
            usage();
            return ExitCode::from(2);
        }
    };

    let Some(handle) = handle.to_str() else {
        eprintln!("maintainer handle must be UTF-8");
        return ExitCode::from(2);
    };
    let path = Path::new(path);
    if let Mode::Checkout { apply } = mode {
        return match checkout::run(handle, path, apply) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("{error}");
                ExitCode::from(2)
            }
        };
    }

    let source = match fs::read_to_string(path) {
        Ok(source) => source,
        Err(error) => {
            eprintln!("could not read {}: {error}", path.display());
            return ExitCode::from(2);
        }
    };

    if let Mode::Preview = mode {
        return match preview_source(&source, handle) {
            Ok(proposal) => {
                for finding in proposal.manual_review {
                    eprintln!(
                        "line {}: manual review: {}",
                        finding.line,
                        finding.expression.trim()
                    );
                }
                print!("{}", proposal.source);
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("{}: {error}", path.display());
                ExitCode::from(2)
            }
        };
    }

    let findings = match scan_source(&source, handle) {
        Ok(findings) => findings,
        Err(error) => {
            eprintln!("{}: {error}", path.display());
            return ExitCode::from(2);
        }
    };

    if findings.is_empty() {
        println!(
            "no maintainer references for '{handle}' found in {}",
            path.display()
        );
        return ExitCode::SUCCESS;
    }

    for finding in findings {
        let label = match finding.kind {
            FindingKind::Direct => "direct reference",
            FindingKind::Scoped => "scoped reference",
            FindingKind::ManualReview => "manual review",
        };
        println!(
            "line {}: {}: {}",
            finding.line,
            label,
            finding.expression.trim()
        );
    }

    ExitCode::SUCCESS
}
