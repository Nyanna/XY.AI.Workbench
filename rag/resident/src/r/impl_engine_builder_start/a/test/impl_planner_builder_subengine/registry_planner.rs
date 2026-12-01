use crate::e::model_registry::ModelRegistry;
use std::sync::Arc;

pub(crate) fn registryPlanner() -> Arc<ModelRegistry> {
    Arc::new(ModelRegistry::with_builtin())
}
