use crate::c::affinity::Affinity;
use crate::c::capability_set::CapabilitySet;
use crate::a::execution_environment::ExecutionEnvironment;
use crate::a::index_id::IndexId;
use crate::a::model_id::ModelId;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
use std::cmp::Ord;
use std::cmp::Ordering;
use std::iter::Iterator;

impl Ord for ResourceRequirements {
    fn cmp(&self, other: &Self) -> Ordering {
        self.kind
            .cmp(&other.kind)
            .then_with(|| self.model.cmp(&other.model))
            .then_with(|| self.index.cmp(&other.index))
            .then_with(|| self.environment.cmp(&other.environment))
            .then_with(|| self.capabilities.iter().cmp(other.capabilities.iter()))
            .then_with(|| self.affinity.cmp(&other.affinity))
    }
}
