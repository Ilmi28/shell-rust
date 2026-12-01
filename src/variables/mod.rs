use std::collections::HashMap;

pub mod helper;

#[derive(Default)]
pub struct VariableRegistry {
    variables: HashMap<String, String>,
}

impl VariableRegistry {
    pub fn add(&mut self, key: String, value: String) {
        self.variables.insert(key, value);
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.variables.get(key).map(|s| s.as_str())
    }
}
