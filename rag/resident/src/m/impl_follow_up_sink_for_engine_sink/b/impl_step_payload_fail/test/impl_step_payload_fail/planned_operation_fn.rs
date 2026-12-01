use crate::a::execution_environment::ExecutionEnvironment;
use crate::e::operation_config::OperationConfig;
use crate::g::operation_descriptor::OperationDescriptor;
use crate::a::operation_kind::OperationKind;
use crate::f::operation_params::OperationParams;
use crate::h::planned_operation::PlannedOperation;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
use std::default::Default;

pub(crate) fn planned_operation() -> PlannedOperation {
    let resource = ResourceRequirements::new(
        ResourceKind::Scorer,
        ExecutionEnvironment::Any,
    );
    PlannedOperation::new(
        OperationDescriptor::new(
            OperationKind::Similarity,
            OperationParams::new(resource),
        ),
        OperationConfig::default(),
    )
}
