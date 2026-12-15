use crate::a::execution_environment::ExecutionEnvironment;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
use crate::a::execution_environment::ExecutionEnvironment::Any;
use crate::a::resource_kind::ResourceKind::Encoder;

pub(crate) fn baseResource() -> ResourceRequirements {
    ResourceRequirements::new(Encoder, Any)
}
