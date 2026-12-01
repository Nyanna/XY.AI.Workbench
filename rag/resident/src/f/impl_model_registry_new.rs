use crate::e::model_registry::ModelRegistry;
use std::collections::HashMap;

impl ModelRegistry {
    pub(crate) fn new() -> ModelRegistry {
        ModelRegistry {
            factories: HashMap::new(),
        }
    }
}
