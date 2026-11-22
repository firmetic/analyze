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
    let sections = value["sections"].as_array().expect("sections is a list");

    let expected = [
        ("section:0", ""),
        ("section:1", ".text"),
        ("section:2", ".data"),
        ("section:3", ".symtab"),
        ("section:4", ".strtab"),
        ("section:5", ".shstrtab"),
    ];

    assert_eq!(
        sections.len(),
        expected.len(),
        "every section header must have a record"
    );
    for (section, (id, name)) in sections.iter().zip(expected) {
        assert_eq!(
            section["id"].as_str(),
            Some(id),
            "section id must match its header index"
        );
        assert_eq!(
            section["name"].as_str(),
            Some(name),
            "section name must match the ELF name table"
        );
    }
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
