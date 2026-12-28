use std::{
    fs,
    path::Path,
    process::{Command, Output},
};

fn proof(action: &str, n: &str, dir: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_proof"))
        .args([action, n])
        .arg(dir)
        .output()
        .unwrap()
}

#[test]
fn rejects_invalid_requests() {
    assert!(!proof("run", "47", Path::new("unused")).status.success());
    assert!(
        !Command::new(env!("CARGO_BIN_EXE_proof"))
            .env("RISC0_DEV_MODE", "1")
            .arg("build")
            .status()
            .unwrap()
            .success()
    );
}

#[test]
#[ignore = "generates a real CPU proof"]
fn round_trip_and_tampering() {
    let dir = std::env::temp_dir().join(format!("prooflayer-{}", std::process::id()));
    let run = proof("run", "10", &dir);
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert_eq!(run.stdout, b"{\"n\":10,\"fibonacci\":55}\n");
    assert!(proof("verify", "10", &dir).status.success());
    assert!(!proof("verify", "11", &dir).status.success());
    assert!(!proof("run", "10", &dir).status.success());
    let check_change = |name: &str, changed: &[u8]| {
        let path = dir.join(name);
        let original = fs::read(&path).unwrap();
        fs::write(&path, changed).unwrap();
        assert!(!proof("verify", "10", &dir).status.success(), "{name}");
        fs::write(path, original).unwrap();
    };
    let mut bytes = fs::read(dir.join("proof.bin")).unwrap();
    let receipt: risc0_zkvm::Receipt = borsh::from_slice(&bytes).unwrap();
    assert!(receipt.verify([0u32; 8]).is_err());
    let middle = bytes.len() / 2;
    bytes[middle] ^= 1;
    check_change("proof.bin", &bytes);
    check_change("result.json", br#"{"n":10,"fibonacci":56}"#);
    let mut manifest: serde_json::Value =
        serde_json::from_slice(&fs::read(dir.join("manifest.json")).unwrap()).unwrap();
    manifest["image_id"] = "0".repeat(64).into();
    check_change("manifest.json", &serde_json::to_vec(&manifest).unwrap());
    for name in ["proof.bin", "result.json", "manifest.json"] {
        fs::remove_file(dir.join(name)).unwrap();
    }
    fs::remove_dir(dir).unwrap();
}
