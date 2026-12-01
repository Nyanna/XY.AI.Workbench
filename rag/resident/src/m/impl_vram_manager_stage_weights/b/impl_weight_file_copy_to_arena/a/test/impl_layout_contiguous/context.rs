use crate::b::task_context::TaskContext;
use crate::a::task_id::TaskId;
use std::string::String;
use std::sync::Arc;

pub(crate) fn context(id: u64) -> Arc<TaskContext<String>> {
    TaskContext::new(TaskId(id), 3, 1)
}
