pub struct Section {
    id: String,
    name: String,
}

impl Section {
    pub fn new(index: u32, name: String) -> Self {
        Self {
            id: format!("section:{index}"),
            name,
        }
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }
}
