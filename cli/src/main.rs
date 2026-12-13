use std::io::{self, Read};
use std::process::ExitCode;
fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.len() == 1 && (args[0] == "-h" || args[0] == "--help") {
        println!("Usage: atto-toolchain plan COMPONENT... < inventory.tsv\nAdvisory dependency set; no catalog authentication or installation.");
        return ExitCode::SUCCESS;
    }
    if args.len() == 1 && (args[0] == "-V" || args[0] == "--version") {
        println!("atto-toolchain {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }
    if args.len() < 2 || args.len() > 11 || args[0] != "plan" {
        eprintln!("atto-toolchain: expected plan and component IDs");
        return ExitCode::from(2);
    }
    let requested: Option<Vec<&str>> = args[1..].iter().map(|a| a.to_str()).collect();
    let Some(requested) = requested else {
        eprintln!("atto-toolchain: non-UTF8 component ID");
        return ExitCode::from(2);
    };
    let mut input = String::new();
    if io::stdin().lock().take(4097).read_to_string(&mut input).is_err() {
        eprintln!("atto-toolchain: invalid inventory input");
        return ExitCode::from(2);
    }
    match atto_toolchain::plan(&input, &requested) {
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
