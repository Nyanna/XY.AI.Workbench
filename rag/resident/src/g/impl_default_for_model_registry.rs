use crate::e::model_registry::ModelRegistry;
use std::default::Default;

impl Default for ModelRegistry {
    fn default() -> Self {
        ModelRegistry::new()
    }
}
