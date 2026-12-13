use std::process::{Command, Output};
fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_atto-toolchain")).args(args).output().unwrap()
}

#[test]
fn actual_preview() {
    let out = run(&["components"]);
    assert!(out.status.success());
    assert!(out.stderr.is_empty());
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.contains("index\tatto-index"));
    assert!(text.contains("build\tatto-build"));
    assert!(text.contains("debug\tatto-debug"));
    assert!(text.contains("format\tatto-format"));
    assert!(text.contains("replay\tatto-replay"));
    assert!(text.contains("not installed or qualified releases"));
}

#[test]
fn unsupported_or_invalid_is_not_success() {
    for args in [&["list"][..], &["install", "index"][..], &["import", "index", "bundle.zip"][..], &["components", "extra"][..], &["unknown"][..]] {
        let out = run(args);
        assert_eq!(out.status.code(), Some(2));
        assert!(out.stdout.is_empty());
        assert!(!out.stderr.is_empty());
    }
}

#[test]
fn help_and_version() {
    for args in [["--help"], ["--version"]] {
        let out = run(&args);
        assert!(out.status.success());
        assert!(!out.stdout.is_empty());
        assert!(out.stderr.is_empty());
    }
}
