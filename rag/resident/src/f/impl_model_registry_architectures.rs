use crate::e::model_registry::ModelRegistry;
use std::iter::Iterator;
use std::string::String;
use std::vec::Vec;

impl ModelRegistry {
    pub(crate) fn architectures(&self) -> Vec<String> {
        let mut ids: Vec<String> = self.factories.keys().cloned().collect();
        ids.sort();
        ids
    }
}
