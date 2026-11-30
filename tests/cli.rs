mod support;

use std::fs;
use std::process::Command;

const BINARY: &str = env!("CARGO_BIN_EXE_firmetic-analyze");

#[test]
fn records_the_evidence_map() {
    let dir = support::workspace("section-ids");
    let elf = support::linked_clean_elf(&dir);
    let output = Command::new(BINARY)
        .arg(&elf)
        .current_dir(&dir)
        .output()
        .expect("run firmetic-analyze");

    assert!(
        output.status.success(),
        "analyser failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let document = fs::read_to_string(dir.join("evidence.json")).expect("evidence.json");
    let value: serde_json::Value =
        serde_json::from_str(&document).expect("evidence.json is valid JSON");

    let expected = serde_json::json!([
        { "id": "section:0", "unavailable": { "name": { "reason": "no_name" } } },
        { "id": "section:1", "name": ".text" },
        { "id": "section:2", "name": ".data" },
        { "id": "section:3", "name": ".symtab" },
        { "id": "section:4", "name": ".strtab" },
        { "id": "section:5", "name": ".shstrtab" },
    ]);

    assert_eq!(
        value["sections"], expected,
        "every section header must have the expected record"
    );
}

#[test]
fn reports_a_missing_argument() {
    let dir = support::workspace("missing-argument");
    let output = Command::new(BINARY)
        .current_dir(&dir)
        .output()
        .expect("run firmetic-analyze");

    assert_eq!(output.status.code(), Some(1));
    assert!(!output.stderr.is_empty(), "stderr should explain the usage");
    assert!(output.stdout.is_empty(), "stdout should be empty");
    assert!(
        !dir.join("evidence.json").exists(),
        "nothing should be written"
    );
}

#[test]
fn reports_an_unreadable_elf() {
    let dir = support::workspace("unreadable-elf");
    fs::write(dir.join("bad.elf"), b"not an ELF file").expect("write bad.elf");

    let output = Command::new(BINARY)
        .arg("bad.elf")
        .current_dir(&dir)
        .output()
        .expect("run firmetic-analyze");

    assert_eq!(output.status.code(), Some(1));
    assert!(
        !output.stderr.is_empty(),
        "stderr should explain the failure"
    );
    assert!(output.stdout.is_empty(), "stdout should be empty");
    assert!(
        !dir.join("evidence.json").exists(),
        "nothing should be written"
    );
}
