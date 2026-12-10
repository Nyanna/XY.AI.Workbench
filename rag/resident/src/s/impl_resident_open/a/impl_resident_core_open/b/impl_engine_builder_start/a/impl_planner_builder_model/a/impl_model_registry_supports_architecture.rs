use crate::e::model_registry::ModelRegistry;

impl ModelRegistry {
    pub(crate) fn supports_architecture(&self, architecture: &str) -> bool {
        self.factories.contains_key(architecture)
    }
}

#[cfg(test)]
#[path = "test/impl_model_registry_supports_architecture.rs"]
mod tests;
