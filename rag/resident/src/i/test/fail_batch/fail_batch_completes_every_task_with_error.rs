use crate::b::complete_error::CompleteError;
use crate::f::task::Task;
use crate::a::task_error::TaskError;
use crate::a::task_state::TaskState;
#[cfg(test)]
use crate::i::fail_batch::tests::claimed_task_resource::claimed_taskResource;
use crate::i::fail_batch::fail_batch;
use std::option::Option::Some;
use std::result::Result::Err;
use std::string::ToString;

#[test]
fn fail_batch_completes_every_task_with_error() {
    let batch = vec![(1, claimed_taskResource()), (2, claimed_taskResource())];
    let rejected = fail_batch(&batch, "model missing", |reason| format!("E:{reason}"));
    assert!(rejected.is_empty());
    for (_, task) in &batch {
        assert_eq!(task.state(), TaskState::Completed);
        assert_eq!(
            task.result(), Some(Err(TaskError::Failed(& "E:model missing".to_string())))
        );
    }
}
