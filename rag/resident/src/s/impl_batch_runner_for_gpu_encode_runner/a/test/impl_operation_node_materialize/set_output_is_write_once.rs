use crate::g::operation_node::OperationNode;
use crate::f::task::Task;
use crate::a::task_error::TaskError;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::test_op_operation::TestOpOperation;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::new_task_operation::new_taskOperation;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::node_with::node_with;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::string::String;
use std::string::ToString;

#[test]
fn set_output_is_write_once() {
    let node = node_with(new_taskOperation());
    assert_eq!(node.set_output("first".to_string()), Ok(()));
    assert_eq!(node.set_output("second".to_string()), Err("second".to_string()));
    assert_eq!(node.output().map(String::as_str), Some("first"));
    assert!(node.task().result().is_none());
}
