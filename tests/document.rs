use firmetic_analyze::document::render;
use firmetic_analyze::evidence::Evidence;
use firmetic_analyze::section::Section;

#[test]
fn renders_the_section_ids() {
    let cases = [("minimum", 0), ("typical", 2), ("maximum", 65_279)];

    for (label, count) in cases {
        let ids = ids(&render(&evidence(count)));
        let expected: Vec<String> = (0..count).map(|index| format!("section:{index}")).collect();

        assert_eq!(ids, expected, "{label}");
    }
}

#[test]
fn renders_the_unavailable_reason_for_a_section_without_a_name() {
    let document = render(&Evidence::new(vec![Section::new(3, 0, b"")]));
    let value: serde_json::Value = serde_json::from_str(&document).expect("valid JSON");

    assert_eq!(
        value["sections"][0]["unavailable"]["name"]["reason"].as_str(),
        Some("no_name")
    );
}

#[test]
fn omits_the_name_for_a_section_without_a_name() {
    let document = render(&Evidence::new(vec![Section::new(3, 0, b"")]));
    let value: serde_json::Value = serde_json::from_str(&document).expect("valid JSON");

    assert!(value["sections"][0].get("name").is_none());
}

#[test]
fn omits_unavailable_when_no_field_is_unavailable() {
    let document = render(&Evidence::new(vec![Section::new(3, 1, b".text")]));
    let value: serde_json::Value = serde_json::from_str(&document).expect("valid JSON");

    assert!(value["sections"][0].get("unavailable").is_none());
}

fn evidence(count: u32) -> Evidence {
    Evidence::new(
        (0..count)
            .map(|index| Section::new(index, 0, b""))
            .collect(),
    )
}

fn ids(document: &str) -> Vec<String> {
    let value: serde_json::Value = serde_json::from_str(document).expect("valid JSON");

    value["sections"]
        .as_array()
        .expect("sections is a list")
        .iter()
        .map(|section| {
            section["id"]
                .as_str()
                .expect("every section has a string id")
                .to_owned()
        })
        .collect()
}
