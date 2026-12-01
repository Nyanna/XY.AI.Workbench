use crate::i::expander::Expander;
use crate::b::idle_notification::IdleNotification;
use crate::a::index_id::IndexId;
use crate::c::model_descriptor::ModelDescriptor;
use crate::e::state_planner::StatePlanner;
use crate::f::subengine::Subengine;
use crate::a::task_kind_tag::TaskKindTag;
use crate::h::task_resolver::TaskResolver;
use crate::j::value_builder::ValueBuilder;
use std::collections::HashMap;
use std::option::Option;
use std::string::String;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::RwLock;
use std::vec::Vec;

pub(crate) struct Planner<D, T, E, V> {
    pub(crate) resolver: Arc<dyn TaskResolver<D, T, E>>,
    pub(crate) values: Arc<dyn ValueBuilder<D, T, E, V>>,
    pub(crate) engines: Vec<(String, Arc<dyn Subengine>)>,
    pub(crate) models: HashMap<String, ModelDescriptor>,
    pub(crate) expanders: HashMap<(String, TaskKindTag), Arc<dyn Expander>>,
    pub(crate) indexes: Vec<IndexId>,
    pub(crate) default_model: Option<String>,
    pub(crate) start_lock: Mutex<()>,
    pub(crate) state: RwLock<StatePlanner>,
    pub(crate) idle: Mutex<IdleNotification>,
}
