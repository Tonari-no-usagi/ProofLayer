use std::process::Command;

#[test]
fn prints_prototype_version() {
    let output = Command::new(env!("CARGO_BIN_EXE_proof")).output().unwrap();
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap().trim(),
        format!("ProofLayer {} (prototype)", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn unsupported_verification_fails() {
    let status = Command::new(env!("CARGO_BIN_EXE_proof"))
        .arg("verify")
        .output()
        .unwrap()
        .status;
    assert!(!status.success());
}
