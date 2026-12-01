use crate::b::claim_error_task::ClaimErrorTask;
use crate::f::task::Task;
use crate::a::task_params::TaskParams;
#[cfg(test)]
use crate::i::fail_batch::tests::test_task_resource::TestTaskResource;
use std::default::Default;

pub(crate) fn claimed_taskResource() -> TestTaskResource {
    let task = TestTaskResource::new(0, TaskParams::default());
    task.claim().unwrap();
    task
}
