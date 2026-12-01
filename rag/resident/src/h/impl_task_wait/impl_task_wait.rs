use crate::d::completion_notifier::CompletionNotifier;
use crate::f::task::Task;
use crate::a::task_error::TaskError;
use crate::e::task_inner::TaskInner;
use std::result::Result;

impl<D, T, E> Task<D, T, E> {
    /// Resolves once the task is Completed or Cancelled; returns the value of `result()`.
    pub(crate) async fn wait(&self) -> Result<&T, TaskError<&E>> {
        self.inner.notifier.wait_for_terminal(|| self.result()).await
    }
}
