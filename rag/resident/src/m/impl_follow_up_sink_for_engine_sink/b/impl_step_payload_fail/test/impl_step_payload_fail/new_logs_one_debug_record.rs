#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::capture_logger::CaptureLogger;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::logger::LOGGER;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::node_operation::NodeOperation;
use crate::a::operation_kind::OperationKind;
use crate::g::operation_node::OperationNode;
use crate::a::resource_kind::ResourceKind;
use crate::f::task::Task;
use crate::a::task_id::TaskId;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::test_op_operation::TestOpOperation;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::new_task_operation::new_taskOperation;
use std::iter::Iterator;
use std::ops::Index;
use std::vec::Vec;

#[test]
fn new_logs_one_debug_record() {
    if log::set_logger(&LOGGER).is_err() {
        return;
    }
    log::set_max_level(log::LevelFilter::Debug);
    let _node: NodeOperation = OperationNode::new(
        TaskId(987_654_321),
        TestOpOperation::with_kinds(OperationKind::Pooling, ResourceKind::Scorer),
        0,
        true,
        new_taskOperation(),
    );
    let records = LOGGER.records.lock().unwrap();
    let matching: Vec<_> = records
        .iter()
        .filter(|(_, msg)| msg.contains("987654321"))
        .collect();
    assert_eq!(matching.len(), 1);
    let (level, msg) = matching[0];
    assert_eq!(* level, log::Level::Debug);
    assert!(msg.contains("Pooling"));
    assert!(msg.contains("Scorer"));
    assert!(msg.contains("true"));
}
