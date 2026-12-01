use crate::a::index_id::IndexId;
use crate::c::model_descriptor::ModelDescriptor;
use crate::e::model_registry::ModelRegistry;
use crate::k::planner_builder::PlannerBuilder;
use crate::a::task_kind_tag::TaskKindTag;
use crate::h::task_resolver::TaskResolver;
use crate::j::value_builder::ValueBuilder;
use std::collections::HashMap;
use std::option::Option::None;
use std::sync::Arc;
use std::vec::Vec;

impl<D, T, E, V> PlannerBuilder<D, T, E, V> {
    pub(crate) fn new(
        registry: Arc<ModelRegistry>,
        resolver: Arc<dyn TaskResolver<D, T, E>>,
        values: Arc<dyn ValueBuilder<D, T, E, V>>,
    ) -> Self {
        Self {
            registry,
            resolver,
            values,
            engines: Vec::new(),
            models: HashMap::new(),
            expanders: HashMap::new(),
            indexes: Vec::new(),
            default_model: None,
        }
    }
}
