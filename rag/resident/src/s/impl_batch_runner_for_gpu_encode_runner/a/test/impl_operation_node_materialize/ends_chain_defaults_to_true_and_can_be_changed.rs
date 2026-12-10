use crate::g::operation_node::OperationNode;
use crate::f::task::Task;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::test_op_operation::TestOpOperation;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::new_task_operation::new_taskOperation;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::node_with::node_with;

#[test]
fn ends_chain_defaults_to_true_and_can_be_changed() {
    let mut node = node_with(new_taskOperation());
    assert!(node.ends_chain());
    node.set_ends_chain(false);
    assert!(! node.ends_chain());
    let node = node.with_ends_chain(true);
    assert!(node.ends_chain());
    assert!(! node.with_ends_chain(false).ends_chain());
}
