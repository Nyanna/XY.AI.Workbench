use crate::a::execution_environment::ExecutionEnvironment;
use crate::f::idle_notice::IdleNotice;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
use std::string::ToString;
use crate::a::execution_environment::ExecutionEnvironment::Any;

pub(crate) fn notice(kind: ResourceKind, key: &str) -> IdleNotice {
    IdleNotice {
        key: key.to_string(),
        kind,
        requirements: ResourceRequirements::new(kind, Any),
    }
}
