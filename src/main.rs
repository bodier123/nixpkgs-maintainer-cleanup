use std::{env, fs, process::ExitCode};

use nixpkgs_maintainer_cleanup::{preview_source, scan_source, FindingKind};

fn usage() {
    eprintln!("usage: nixpkgs-maintainer-cleanup [--preview] HANDLE FILE.nix");
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args().skip(1).collect();
    let (preview, handle, path) = match args.as_slice() {
        [handle, path] if handle != "--preview" => (false, handle, path),
        [flag, handle, path] if flag == "--preview" => (true, handle, path),
        _ => {
            usage();
            return ExitCode::from(2);
        }
    };

    let source = match fs::read_to_string(path) {
        Ok(source) => source,
        Err(error) => {
            eprintln!("could not read {path}: {error}");
            return ExitCode::from(2);
        }
    };

    if preview {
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
                eprintln!("{path}: {error}");
                ExitCode::from(2)
            }
        };
    }

    let findings = match scan_source(&source, handle) {
        Ok(findings) => findings,
        Err(error) => {
            eprintln!("{path}: {error}");
            return ExitCode::from(2);
        }
    };

    if findings.is_empty() {
        println!("no maintainer references for '{handle}' found in {path}");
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
