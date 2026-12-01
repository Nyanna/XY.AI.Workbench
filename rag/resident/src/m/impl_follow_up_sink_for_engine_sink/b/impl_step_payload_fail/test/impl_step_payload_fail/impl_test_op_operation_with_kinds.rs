use crate::a::execution_environment::ExecutionEnvironment;
use crate::a::operation_kind::OperationKind;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::test_op_operation::TestOpOperation;

impl TestOpOperation {
    pub(crate) fn with_kinds(kind: OperationKind, resource: ResourceKind) -> Self {
        Self {
            kind,
            requirements: ResourceRequirements::new(resource, ExecutionEnvironment::Any),
        }
    }
}
