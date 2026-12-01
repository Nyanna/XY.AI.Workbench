use crate::a::operation_kind::OperationKind;
use crate::a::resource_kind::ResourceKind;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::test_op_operation::TestOpOperation;

impl TestOpOperation {
    pub(crate) fn new(kind: ResourceKind) -> Self {
        Self::with_kinds(OperationKind::Embedding, kind)
    }
}
