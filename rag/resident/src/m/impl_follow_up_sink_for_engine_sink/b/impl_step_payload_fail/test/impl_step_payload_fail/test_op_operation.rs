use crate::a::operation_kind::OperationKind;
use crate::e::resource_requirements::ResourceRequirements;

pub(crate) struct TestOpOperation {
    pub(crate) kind: OperationKind,
    pub(crate) requirements: ResourceRequirements,
}
