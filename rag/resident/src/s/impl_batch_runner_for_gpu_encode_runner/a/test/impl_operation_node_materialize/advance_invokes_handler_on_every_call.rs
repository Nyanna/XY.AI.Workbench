use crate::o::impl_step_closer_close_output::a::advance_error::AdvanceError;
use crate::g::operation_node::OperationNode;
use crate::a::resource_kind::ResourceKind;
use crate::f::task::Task;
use crate::a::task_id::TaskId;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::test_op_operation::TestOpOperation;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::claimed_task_operation::claimed_taskOperation;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::handler_operation::handlerOperation;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::node_with::node_with;
use std::clone::Clone;
use std::string::ToString;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;

#[test]
fn advance_invokes_handler_on_every_call() {
    let calls = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&calls);
    let node = node_with(claimed_taskOperation())
        .with_continuation(
            handlerOperation(move |_, task| {
                counter.fetch_add(1, Ordering::SeqCst);
                vec![
                    OperationNode::new(TaskId(1), TestOpOperation::new(ResourceKind::Tokenizer),
                                       0, false, task.clone(),)
                ]
            }),
        );
    node.set_output("out".to_string()).unwrap();
    assert_eq!(node.advance().unwrap().len(), 1);
    assert_eq!(node.advance().unwrap().len(), 1);
    assert_eq!(calls.load(Ordering::SeqCst), 2);
}
