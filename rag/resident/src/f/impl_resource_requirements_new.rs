use crate::c::affinity::Affinity;
use crate::c::capability_set::CapabilitySet;
use crate::a::execution_environment::ExecutionEnvironment;
use crate::a::index_id::IndexId;
use crate::a::model_id::ModelId;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
use std::option::Option::None;

impl ResourceRequirements {
    pub(crate) fn new(kind: ResourceKind, environment: ExecutionEnvironment) -> Self {
        Self {
            kind,
            model: None,
            index: None,
            environment,
            capabilities: CapabilitySet::new(),
            affinity: None,
        }
    }
}
