use crate::d::completion_notifier::CompletionNotifier;
use crate::f::task::Task;
use crate::e::task_inner::TaskInner;
use std::clone::Clone;

impl<D, T, E> Task<D, T, E> {
    fn notifier(&self) -> CompletionNotifier {
        self.inner.notifier.clone()
    }
}
