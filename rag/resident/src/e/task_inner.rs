use crate::d::completion_notifier::CompletionNotifier;
use crate::a::task_params::TaskParams;
use std::option::Option;
use std::result::Result;
use std::sync::Mutex;
use std::sync::OnceLock;
use std::sync::atomic::AtomicU8;

pub(crate) struct TaskInner<D, T, E> {
    pub(crate) params: TaskParams,
    pub(crate) state: AtomicU8,
    pub(crate) payload: Mutex<Option<D>>,
    pub(crate) result: OnceLock<Result<T, E>>,
    pub(crate) notifier: CompletionNotifier,
}
