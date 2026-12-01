use crate::a::task_id::TaskId;
use std::sync::OnceLock;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::AtomicUsize;

pub(crate) struct TaskContext<E> {
    pub(crate) id: TaskId,
    pub(crate) priority: i32,
    pub(crate) open: AtomicUsize,
    pub(crate) cancelled: AtomicBool,
    pub(crate) first_error: OnceLock<E>,
}
