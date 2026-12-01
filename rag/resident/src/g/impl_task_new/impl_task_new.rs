use crate::d::completion_notifier::CompletionNotifier;
use crate::a::enqueued::ENQUEUED;
use crate::f::task::Task;
use crate::e::task_inner::TaskInner;
use crate::a::task_params::TaskParams;
use std::option::Option::Some;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::OnceLock;
use std::sync::atomic::AtomicU8;

impl<D, T, E> Task<D, T, E> {
    pub(crate) fn new(data: D, params: TaskParams) -> Self {
        Self {
            inner: Arc::new(TaskInner {
                params,
                state: AtomicU8::new(ENQUEUED),
                payload: Mutex::new(Some(data)),
                result: OnceLock::new(),
                notifier: CompletionNotifier::new(),
            }),
        }
    }
}
