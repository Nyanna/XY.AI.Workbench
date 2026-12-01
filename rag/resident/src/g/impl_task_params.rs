use crate::f::task::Task;
use crate::e::task_inner::TaskInner;
use crate::a::task_params::TaskParams;

impl<D, T, E> Task<D, T, E> {
    pub(crate) fn params(&self) -> &TaskParams {
        &self.inner.params
    }
}
