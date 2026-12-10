use crate::f::task::Task;
use crate::a::task_error::TaskError;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::test_task_operation::TestTaskOperation;
use std::clone::Clone;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;

pub(crate) fn result_of(task: &TestTaskOperation) -> Option<Result<String, String>> {
    task.result()
        .map(|r| match r {
            Ok(v) => Ok(v.clone()),
            Err(_) => Err("error".to_string()),
        })
}
