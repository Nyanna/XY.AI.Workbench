use crate::f::task::Task;
use crate::a::task_id::TaskId;
use crate::g::task_spec::TaskSpec;
use std::marker::Send;
use std::marker::Sync;

/// Reads task kind and parameters from the claimed task data.
pub(crate) trait TaskResolver<D, T, E>: Send + Sync {
    fn resolve(&self, task: &Task<D, T, E>, data: &D) -> (TaskId, TaskSpec);
}
