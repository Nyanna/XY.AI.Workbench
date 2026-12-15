use std::env::args_os;
use std::path::PathBuf;
use std::process::ExitCode;
use rust_check::check_project;
fn main() -> ExitCode {
    let mut args = args_os().skip(1);
    let project = args.next();
    if args.next().is_some() {
        eprintln!("usage: rust-check [PROJECT_DIR]");
        return ExitCode::from(2);
    }
    if project.as_ref().is_some_and(|arg| arg == "--help" || arg == "-h") {
        println!(
            "usage: rust-check [PROJECT_DIR]\n\nCheck Rust sources using PROJECT_DIR/rust-check.toml (default PROJECT_DIR: .)."
        );
        return ExitCode::SUCCESS;
    }
    let project = project.map_or_else(|| PathBuf::from("."), PathBuf::from);
    match check_project(&project) {
        Ok(diagnostics) if diagnostics.is_empty() => ExitCode::SUCCESS,
        Ok(diagnostics) => {
            for diagnostic in diagnostics {
                let file = diagnostic
                    .file
                    .strip_prefix(&project)
                    .unwrap_or(&diagnostic.file);
                eprintln!(
                    "{}:{}: {}: {}", file.display(), diagnostic.line, diagnostic.rule,
                    diagnostic.message
                );
            }
            ExitCode::from(1)
        }
        Err(error) => {
            eprintln!("rust-check: {error}");
            ExitCode::from(2)
        }
    }
}
