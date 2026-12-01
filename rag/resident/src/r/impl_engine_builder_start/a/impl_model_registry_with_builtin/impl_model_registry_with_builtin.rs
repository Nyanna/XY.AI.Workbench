use crate::e::model_registry::ModelRegistry;
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::a::build_bert_encoder::build_bert_encoder::build_bert_encoder;
use std::sync::Arc;

impl ModelRegistry {
    pub(crate) fn with_builtin() -> ModelRegistry {
        let mut registry = ModelRegistry::new();
        registry.register_architecture(BERT_ARCHITECTURE, Arc::new(build_bert_encoder));
        registry
    }
}

pub(crate) const BERT_ARCHITECTURE: &str = "bert";

#[cfg(test)]
#[path = "test/impl_model_registry_with_builtin.rs"]
mod tests;
