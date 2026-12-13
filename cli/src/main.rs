use atto_toolchain_core::{COMPONENTS, LAUNCHER_BASELINE};
use std::process::ExitCode;
use std::io::{self, Read};

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.first().is_some_and(|arg| arg == "plan") { return preview(&args[1..]); }
    match args.as_slice() {
        [] => usage(),
        [arg] if arg == "--help" || arg == "-h" => usage(),
        [arg] if arg == "--version" || arg == "-V" => println!("atto-toolchain {}", env!("CARGO_PKG_VERSION")),
        [arg] if arg == "components" => {
            println!("source-observed component IDs (not installed or qualified releases)");
            println!("launcher baseline: {LAUNCHER_BASELINE}");
            for (id, bin) in COMPONENTS { println!("{id}\t{bin}"); }
        }
        _ => {
            eprintln!("atto-toolchain: standalone catalog operations unavailable; use the existing atto toolchain command with an approved launcher catalog");
            return ExitCode::from(2);
        }
    }
    ExitCode::SUCCESS
}

fn usage() {
    println!("Usage: atto-toolchain components | plan COMPONENT... < inventory.tsv\nRead-only source inventory. list/install/import remain in the existing launcher until extraction.");
}

fn preview(args: &[std::ffi::OsString]) -> ExitCode {
    if args.is_empty() || args.len() > COMPONENTS.len() {
        eprintln!("atto-toolchain: invalid request count");
        return ExitCode::from(2);
    }
    let Some(requested) = args.iter().map(|a| a.to_str()).collect::<Option<Vec<_>>>() else {
        eprintln!("atto-toolchain: invalid UTF-8 component ID");
        return ExitCode::from(2);
    };
    if atto_toolchain_core::selection(&requested).is_err() {
        eprintln!("atto-toolchain: unknown or duplicate request");
        return ExitCode::from(2);
    }
    let mut input = String::new();
    if io::stdin().lock().take(4097).read_to_string(&mut input).is_err() {
        eprintln!("atto-toolchain: invalid inventory input");
        return ExitCode::from(2);
    }
    match atto_toolchain_core::plan(&input, &requested) {
        Ok(selected) => {
            println!("advisory-only");
            for id in selected { println!("{id}"); }
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("atto-toolchain: {message}");
            ExitCode::from(2)
        }
    }
}
