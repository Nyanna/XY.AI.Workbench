use crate::i::expander::Expander;
use crate::a::index_id::IndexId;
use crate::c::model_descriptor::ModelDescriptor;
use crate::e::model_registry::ModelRegistry;
use crate::f::subengine::Subengine;
use crate::a::task_kind_tag::TaskKindTag;
use crate::h::task_resolver::TaskResolver;
use crate::j::value_builder::ValueBuilder;
use std::collections::HashMap;
use std::option::Option;
use std::string::String;
use std::sync::Arc;
use std::vec::Vec;

pub(crate) struct PlannerBuilder<D, T, E, V> {
    pub(crate) registry: Arc<ModelRegistry>,
    pub(crate) resolver: Arc<dyn TaskResolver<D, T, E>>,
    pub(crate) values: Arc<dyn ValueBuilder<D, T, E, V>>,
    pub(crate) engines: Vec<(String, Arc<dyn Subengine>)>,
    pub(crate) models: HashMap<String, ModelDescriptor>,
    pub(crate) expanders: HashMap<(String, TaskKindTag), Arc<dyn Expander>>,
    pub(crate) indexes: Vec<IndexId>,
    pub(crate) default_model: Option<String>,
}
