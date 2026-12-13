use atto_install_core::{selection, LAUNCHER_BASELINE};
use std::process::ExitCode;

fn fail(reason: &str) -> ExitCode {
    eprintln!("atto-install: {reason}");
    ExitCode::from(2)
}

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    match args.as_slice() {
        [arg] if arg == "--help" || arg == "-h" => {
            println!("Usage: atto-install --plan COMPONENT...\nRead-only selection preview; no installation or release resolution.");
            return ExitCode::SUCCESS;
        }
        [arg] if arg == "--version" || arg == "-V" => {
            println!("atto-install {}", env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }
        _ => {}
    }
    if !args.first().is_some_and(|arg| arg == "--plan") {
        return fail("standalone installation is unavailable; use the existing atto toolchain install command with an approved launcher catalog, or --plan to preview");
    }
    let Some(names) = args[1..].iter().map(|arg| arg.to_str()).collect::<Option<Vec<_>>>() else {
        return fail("component identifiers must be UTF-8");
    };
    let plan = match selection(&names) { Ok(p) => p, Err(e) => return fail(e) };
    println!("selection preview only; no versions resolved, no installation");
    println!("launcher baseline: {LAUNCHER_BASELINE}");
    for (id, bin) in plan { println!("{id}\t{bin}"); }
    ExitCode::SUCCESS
}
