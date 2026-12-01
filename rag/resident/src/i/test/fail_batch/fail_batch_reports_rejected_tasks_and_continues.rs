use crate::b::complete_error::CompleteError;
use crate::f::task::Task;
use crate::a::task_params::TaskParams;
use crate::a::task_state::TaskState;
#[cfg(test)]
use crate::i::fail_batch::tests::test_task_resource::TestTaskResource;
#[cfg(test)]
use crate::i::fail_batch::tests::claimed_task_resource::claimed_taskResource;
use crate::i::fail_batch::fail_batch;
use std::clone::Clone;
use std::default::Default;
use std::ops::Index;
use std::string::ToString;

#[test]
fn fail_batch_reports_rejected_tasks_and_continues() {
    let unclaimed = TestTaskResource::new(0, TaskParams::default());
    let batch = vec![
        (1, claimed_taskResource()), (2, unclaimed.clone()), (3, claimed_taskResource())
    ];
    let rejected = fail_batch(&batch, "x", |reason| reason.to_string());
    assert_eq!(rejected, vec![(2, CompleteError::NotClaimed(TaskState::Enqueued))]);
    assert_eq!(batch[0].1.state(), TaskState::Completed);
    assert_eq!(batch[2].1.state(), TaskState::Completed);
    assert_eq!(unclaimed.state(), TaskState::Enqueued);
}
