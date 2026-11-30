use firmetic_analyze::section::{NameField, Section};

#[test]
fn derives_the_id_from_the_section_index() {
    let cases = [
        (0, "section:0"),
        (42, "section:42"),
        (4_294_967_294, "section:4294967294"),
    ];

    for (index, expected) in cases {
        assert_eq!(Section::new(index, 0, b"").id(), expected);
    }
}

#[test]
fn records_the_name_when_the_name_index_is_not_zero() {
    let cases = [
        (1, b"x".as_slice(), "x"),
        (3, b".text".as_slice(), ".text"),
        (u32::MAX, b".text".as_slice(), ".text"),
    ];

    for (sh_name, bytes, expected) in cases {
        assert!(matches!(
            Section::new(3, sh_name, bytes).name(),
            NameField::Value(name) if name == expected
        ));
    }
}

#[test]
fn records_no_name_as_an_unavailable_reason_when_the_name_index_is_zero() {
    let section = Section::new(3, 0, b"");

    assert!(matches!(section.name(), NameField::NoName));
}
