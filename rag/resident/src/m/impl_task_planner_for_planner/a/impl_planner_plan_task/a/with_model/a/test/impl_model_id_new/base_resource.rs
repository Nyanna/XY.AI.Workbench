use crate::a::execution_environment::ExecutionEnvironment::Any;
use crate::a::resource_kind::ResourceKind::Encoder;
use crate::e::resource_requirements::ResourceRequirements;

pub(crate) fn baseResource() -> ResourceRequirements {
    ResourceRequirements::new(Encoder, Any)
}
