use crate::f::task::Task;
use crate::e::task_inner::TaskInner;
use crate::a::task_state::TaskState;
use std::sync::atomic::Ordering;

impl<D, T, E> Task<D, T, E> {
    pub(crate) fn state(&self) -> TaskState {
        TaskState::from_raw(self.inner.state.load(Ordering::Acquire))
    }
}
