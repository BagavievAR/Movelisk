use std::process::{Command, Output};

fn host(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_movelisk-host"))
        .args(args)
        .output()
        .expect("failed to start the Movelisk host")
}

#[test]
fn host_and_core_share_the_workspace_version() {
    for flag in ["--version", "-V"] {
        let output = host(&[flag]);
        assert!(output.status.success());
        assert!(output.stderr.is_empty());
        let expected = format!("Movelisk {}", env!("CARGO_PKG_VERSION"));
        assert_eq!(String::from_utf8(output.stdout).unwrap().trim(), expected);
    }
}

#[test]
fn development_build_prints_usage_by_default() {
    let default = host(&[]);
    assert!(default.status.success());
    assert!(default.stderr.is_empty());
    assert!(String::from_utf8_lossy(&default.stdout).contains("Usage: movelisk-host"));
    for flag in ["--help", "-h"] {
        let output = host(&[flag]);
        assert!(output.status.success());
        assert_eq!(output.stdout, default.stdout);
    }
}

#[test]
fn rejects_unknown_or_extra_arguments() {
    for args in [
        &["--unknown"][..],
        &["--version", "--help"],
        &["-h", "extra"],
    ] {
        let output = host(args);
        assert_eq!(output.status.code(), Some(2));
        assert!(output.stdout.is_empty());
        assert!(String::from_utf8_lossy(&output.stderr).contains("--help"));
    }
}
