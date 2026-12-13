use atto_toolchain_core::{COMPONENTS, LAUNCHER_BASELINE};
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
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
    println!("Usage: atto-toolchain components\nRead-only source inventory. list/install/import remain in the existing launcher until extraction.");
}
