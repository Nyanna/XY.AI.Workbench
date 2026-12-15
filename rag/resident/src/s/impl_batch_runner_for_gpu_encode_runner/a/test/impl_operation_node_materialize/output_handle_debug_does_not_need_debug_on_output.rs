use crate::g::operation_node::OperationNode;
use crate::a::output_handle::OutputHandle;
use crate::a::resource_kind::ResourceKind;
use crate::f::task::Task;
use crate::a::task_id::TaskId;
use crate::a::task_params::TaskParams;
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::test_op_operation::TestOpOperation;
use std::default::Default;
use crate::a::resource_kind::ResourceKind::Encoder;

#[test]
fn output_handle_debug_does_not_need_debug_on_output() {
    struct Opaque;
    let cell: OperationNode<TestOpOperation, u32, Opaque, (), ()> = OperationNode::new(
        TaskId(1),
        TestOpOperation::new(Encoder),
        0,
        false,
        Task::new((), TaskParams::default()),
    );
    let handle = cell.output_handle();
    assert!(format!("{handle:?}") .contains("false"));
    assert!(cell.set_output(Opaque).is_ok());
    assert!(format!("{handle:?}") .contains("true"));
}
