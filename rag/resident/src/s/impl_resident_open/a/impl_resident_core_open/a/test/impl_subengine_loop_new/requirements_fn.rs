use crate::a::execution_environment::ExecutionEnvironment;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
use crate::a::execution_environment::ExecutionEnvironment::Any;

pub(crate) fn requirements(kind: ResourceKind) -> ResourceRequirements {
    ResourceRequirements::new(kind, Any)
}
