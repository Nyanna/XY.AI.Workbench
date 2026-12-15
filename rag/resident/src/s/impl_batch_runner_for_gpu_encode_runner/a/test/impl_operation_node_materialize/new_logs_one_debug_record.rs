use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::capture_logger::CaptureLogger;
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::logger::LOGGER;
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::node_operation::NodeOperation;
use crate::a::operation_kind::OperationKind;
use crate::g::operation_node::OperationNode;
use crate::a::resource_kind::ResourceKind;
use crate::f::task::Task;
use crate::a::task_id::TaskId;
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::test_op_operation::TestOpOperation;
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::new_task_operation::new_taskOperation;
use std::iter::Iterator;
use std::ops::Index;
use std::vec::Vec;
use crate::a::operation_kind::OperationKind::Pooling;
use crate::a::resource_kind::ResourceKind::Scorer;
use log::LevelFilter::Debug;
use log::set_logger;
use log::set_max_level;

#[test]
fn new_logs_one_debug_record() {
    if set_logger(&LOGGER).is_err() {
        return;
    }
    set_max_level(Debug);
    let _node: NodeOperation = OperationNode::new(
        TaskId(987_654_321),
        TestOpOperation::with_kinds(Pooling, Scorer),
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
