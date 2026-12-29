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
fn invalid_bundles_fail_without_output() {
    let dir = std::env::temp_dir().join(format!("prooflayer-invalid-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let manifest = dir.join("manifest.json");
    let result = dir.join("result.json");
    let receipt = dir.join("proof.bin");
    let reject = || {
        let output = proof("verify", "10", &dir);
        assert_eq!(output.status.code(), Some(1));
        assert!(output.stdout.is_empty());
        assert_eq!(
            output.stderr,
            b"Error: invalid proof bundle or verification resource limit exceeded\n"
        );
    };
    let build = Command::new(env!("CARGO_BIN_EXE_proof"))
        .arg("build")
        .output()
        .unwrap();
    assert!(build.status.success());
    let id = String::from_utf8(build.stdout).unwrap();
    let metadata = serde_json::json!({
        "engine":"risc0-zkvm", "version":"3.2.0", "image_id":id.trim(), "n":10,
    });
    fs::write(&manifest, serde_json::to_vec(&metadata).unwrap()).unwrap();
    fs::write(&result, b"{}").unwrap();
    reject();
    for bytes in [&[][..], &[0, 1], &[255], &[0, 255, 255, 255, 255]] {
        fs::write(&receipt, bytes).unwrap();
        reject();
    }
    for (path, size) in [
        (&receipt, 16 * 1024 * 1024),
        (&result, 4096),
        (&manifest, 4096),
    ] {
        let original = fs::read(path).unwrap();
        fs::File::create(path).unwrap().set_len(size + 1).unwrap();
        reject();
        fs::write(path, original).unwrap();
    }
    fs::remove_file(&receipt).unwrap();
    std::os::unix::fs::symlink(&result, &receipt).unwrap();
    reject();
    for path in [manifest, result, receipt] {
        fs::remove_file(path).unwrap();
    }
    fs::remove_dir(dir).unwrap();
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
        let rejected = proof("verify", "10", &dir);
        assert_eq!(rejected.status.code(), Some(1), "{name}");
        assert!(rejected.stdout.is_empty());
        fs::write(path, original).unwrap();
    };
    let mut bytes = fs::read(dir.join("proof.bin")).unwrap();
    check_change("proof.bin", &bytes[..bytes.len() - 1]);
    check_change("manifest.json", b"{");
    check_change("result.json", b"{");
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
