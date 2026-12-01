use crate::k::batch_probe::BatchProbe;
use crate::d::index::Index;
use crate::a::index_id::IndexId;
use crate::c::model_descriptor::ModelDescriptor;
use crate::e::model_registry::ModelRegistry;
use crate::d::plan_error_fn::PlanErrorFn;
use crate::a::pool_config::PoolConfig;
use crate::p::subengine_spec::SubengineSpec;
use crate::h::task_resolver::TaskResolver;
use crate::j::value_builder::ValueBuilder;
use std::option::Option;
use std::string::String;
use std::sync::Arc;
use std::vec::Vec;

pub(crate) struct EngineBuilder<D, T, E, V, R, OE> {
    pub(crate) registry: Option<Arc<ModelRegistry>>,
    pub(crate) models: Vec<ModelDescriptor>,
    pub(crate) default_model: Option<String>,
    pub(crate) resolver: Option<Arc<dyn TaskResolver<D, T, E>>>,
    pub(crate) values: Option<Arc<dyn ValueBuilder<D, T, E, V>>>,
    pub(crate) plan_error: Option<PlanErrorFn<E>>,
    pub(crate) batch_probe: Option<BatchProbe<D, E>>,
    pub(crate) subengines: Vec<SubengineSpec<D, T, E, V, R, OE>>,
    pub(crate) indexes: Vec<(IndexId, Arc<dyn Index>)>,
    pub(crate) workers: Option<PoolConfig>,
}
