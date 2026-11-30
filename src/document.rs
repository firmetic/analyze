use serde::Serialize;

use crate::evidence::Evidence;
use crate::section::NameField;

#[derive(Serialize)]
struct Document<'a> {
    sections: Vec<SectionView<'a>>,
}

impl<'a> Document<'a> {
    fn new(evidence: &'a Evidence) -> Self {
        Self {
            sections: evidence.sections().iter().map(SectionView::new).collect(),
        }
    }
}

#[derive(Serialize)]
struct SectionView<'a> {
    id: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    unavailable: Option<UnavailableView>,
}

impl<'a> SectionView<'a> {
    fn new(section: &'a crate::section::Section) -> Self {
        let (name, unavailable) = match section.name() {
            NameField::Value(name) => (Some(name.as_str()), None),
            NameField::NoName => (
                None,
                Some(UnavailableView {
                    name: ReasonView { reason: "no_name" },
                }),
            ),
        };

        Self {
            id: section.id(),
            name,
            unavailable,
        }
    }
}

#[derive(Serialize)]
struct UnavailableView {
    name: ReasonView,
}

#[derive(Serialize)]
struct ReasonView {
    reason: &'static str,
}

pub fn render(evidence: &Evidence) -> String {
    let document = Document::new(evidence);

    let mut text = serde_json::to_string(&document).expect("a valid document serializes");
    text.push('\n');
    text
}
