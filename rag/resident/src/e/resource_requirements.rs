use crate::c::affinity::Affinity;
use crate::c::capability_set::CapabilitySet;
use crate::a::execution_environment::ExecutionEnvironment;
use crate::a::index_id::IndexId;
use crate::a::model_id::ModelId;
use crate::d::requirements::Requirements;
use crate::a::resource_kind::ResourceKind;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::option::Option;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct ResourceRequirements {
    pub(crate) kind: ResourceKind,
    pub(crate) model: Option<ModelId>,
    pub(crate) index: Option<IndexId>,
    pub(crate) environment: ExecutionEnvironment,
    pub(crate) capabilities: Requirements,
    pub(crate) affinity: Option<Affinity>,
}

#[cfg(test)]
#[path = "test/resource_requirements.rs"]
mod tests;
