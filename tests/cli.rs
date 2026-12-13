use std::process::{Command, Output};
fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_atto-install")).args(args).output().unwrap()
}

#[test]
fn actual_preview() {
    let out = run(&["--plan", "index", "build"]);
    assert!(out.status.success());
    assert!(out.stderr.is_empty());
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.contains("index\tatto-index"));
    assert!(text.contains("build\tatto-build"));
    let added = run(&["--plan", "debug", "format", "replay"]);
    assert!(added.status.success());
    let added = String::from_utf8(added.stdout).unwrap();
    for row in ["debug\tatto-debug", "format\tatto-format", "replay\tatto-replay"] {
        assert!(added.contains(row));
    }
    assert!(text.contains("no versions resolved, no installation"));
}

#[test]
fn unsupported_or_invalid_is_not_success() {
    for args in [&[][..], &["index"][..], &["--plan"][..], &["--plan", "index", "unknown"][..], &["--plan", "index", "index"][..]] {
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
