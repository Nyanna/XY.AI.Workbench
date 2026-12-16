use crate::f::task::Task;
use crate::a::task_error::TaskError;
use crate::e::task_inner::TaskInner;
use crate::a::task_state::TaskState;
use crate::a::task_error::TaskError::Failed;
use crate::a::task_state::TaskState::Claimed;
use crate::a::task_state::TaskState::Completed;
use crate::a::task_state::TaskState::Enqueued;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

impl<D, T, E> Task<D, T, E> {
    /// `None` until the task is Completed or Cancelled.
    pub(crate) fn result(&self) -> Option<Result<&T, TaskError<&E>>> {
        match self.state() {
            Completed => {
                self.inner
                    .result
                    .get()
                    .map(|r| match r {
                        Ok(value) => Ok(value),
                        Err(error) => Err(Failed(error)),
                    })
            }
            TaskState::Cancelled => Some(Err(TaskError::Cancelled)),
            Enqueued | Claimed => None,
        }
    }
}
