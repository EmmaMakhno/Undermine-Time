//! Command line entry of `spec-index`.
//!
//! Usage: `spec-index [SPEC_DIRECTORY]`. The default directory is `spec`.
//! The program also reads `GDD.md` in the directory above it, and runs
//! each calculation script `<SPEC_DIRECTORY>/calc/<file code>.py` of a rule
//! file with `python3` (`spec/README.md` section 14).
//! Exit code 0: `index.md` was written. Exit code 1: at least one check
//! failed and `index.md` was not written. Exit code 2: a file could not be
//! read or written.

use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let dir = PathBuf::from(args.next().unwrap_or_else(|| "spec".to_string()));
    if args.next().is_some() {
        eprintln!("usage: spec-index [SPEC_DIRECTORY]");
        return ExitCode::from(2);
    }
    match spec_index::run(&dir) {
        Ok(summary) => {
            println!(
                "spec-index: wrote {} ({} rules, {} rule files, {} parameters: \
                 {} with a value, {} with a missing value, {} formula only)",
                dir.join("index.md").display(),
                summary.rules,
                summary.rule_files,
                summary.parameters.total(),
                summary.parameters.with_value,
                summary.parameters.value_missing,
                summary.parameters.formula_only
            );
            ExitCode::SUCCESS
        }
        Err(spec_index::RunError::Io(message)) => {
            eprintln!("spec-index: {message}");
            ExitCode::from(2)
        }
        Err(spec_index::RunError::Checks(errors)) => {
            for error in &errors {
                eprintln!("error: {error}");
            }
            eprintln!(
                "spec-index: {} error(s); index.md was not written",
                errors.len()
            );
            ExitCode::from(1)
        }
    }
}
