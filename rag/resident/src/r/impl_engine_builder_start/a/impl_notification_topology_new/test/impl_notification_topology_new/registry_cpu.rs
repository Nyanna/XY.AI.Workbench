use crate::e::model_registry::ModelRegistry;
use std::sync::Arc;

pub(crate) fn registryCpu() -> Arc<ModelRegistry> {
    Arc::new(ModelRegistry::with_builtin())
}
