use crate::b::has_operation_kind::HasOperationKind;
use crate::f::has_resource_requirements::HasResourceRequirements;
use crate::a::operation_kind::OperationKind;
use crate::g::operation_node::OperationNode;
use crate::i::planned_node::PlannedNode;
use crate::h::planned_operation::PlannedOperation;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
use crate::f::task::Task;
use crate::a::task_id::TaskId;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::new_task_operation::new_taskOperation;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::planned_operation_fn::planned_operation;
use std::string::String;

#[test]
fn planned_operation_provides_both_traits() {
    let operation = planned_operation();
    assert_eq!(operation.operation_kind(), OperationKind::Similarity);
    assert_eq!(operation.resource_requirements().kind(), ResourceKind::Scorer);
    let node: PlannedNode<u32, String, String, String> = OperationNode::new(
        TaskId(3),
        operation,
        5,
        true,
        new_taskOperation(),
    );
    assert_eq!(node.task_id(), TaskId(3));
    assert_eq!(node.operation().operation_kind(), OperationKind::Similarity);
}
