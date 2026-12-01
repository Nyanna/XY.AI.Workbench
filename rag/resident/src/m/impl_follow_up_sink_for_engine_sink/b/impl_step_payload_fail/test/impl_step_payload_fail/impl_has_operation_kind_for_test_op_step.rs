use crate::b::has_operation_kind::HasOperationKind;
use crate::a::operation_kind::OperationKind;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::test_op_step::TestOpStep;

impl HasOperationKind for TestOpStep {
    fn operation_kind(&self) -> OperationKind {
        OperationKind::Embedding
    }
}
