use crate::b::complete_error::CompleteError;
use crate::f::task::Task;
use crate::a::task_params::TaskParams;
use crate::a::task_state::TaskState;
#[cfg(test)]
use crate::i::fail_batch::tests::test_task_resource::TestTaskResource;
use crate::i::fail_batch::fail_batch;
use std::default::Default;
use std::string::ToString;

#[test]
fn fail_batch_reports_cancelled_task() {
    let task = TestTaskResource::new(0, TaskParams::default());
    assert!(task.cancel());
    let rejected = fail_batch(&[(5, task)], "x", |reason| reason.to_string());
    assert_eq!(rejected, vec![(5, CompleteError::NotClaimed(TaskState::Cancelled))]);
}
