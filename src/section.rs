pub enum NameField {
    Value(String),
    NoName,
}

pub struct Section {
    id: String,
    name: NameField,
}

impl Section {
    pub fn new(index: u32, sh_name: u32, bytes: &[u8]) -> Self {
        let name = if sh_name == 0 {
            NameField::NoName
        } else {
            NameField::Value(String::from_utf8_lossy(bytes).into_owned())
        };

        Self {
            id: format!("section:{index}"),
            name,
        }
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn name(&self) -> &NameField {
        &self.name
    }
}
