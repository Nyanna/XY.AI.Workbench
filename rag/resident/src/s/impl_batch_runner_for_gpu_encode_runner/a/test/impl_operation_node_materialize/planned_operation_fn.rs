use crate::a::execution_environment::ExecutionEnvironment::Any;
use crate::a::operation_kind::OperationKind::Similarity;
use crate::a::resource_kind::ResourceKind::Scorer;
use crate::e::operation_config::OperationConfig;
use crate::g::operation_descriptor::OperationDescriptor;
use crate::f::operation_params::OperationParams;
use crate::h::planned_operation::PlannedOperation;
use crate::e::resource_requirements::ResourceRequirements;
use std::default::Default;

pub(crate) fn planned_operation() -> PlannedOperation {
    let resource = ResourceRequirements::new(
        Scorer,
        Any,
    );
    PlannedOperation::new(
        OperationDescriptor::new(
            Similarity,
            OperationParams::new(resource),
        ),
        OperationConfig::default(),
    )
}
