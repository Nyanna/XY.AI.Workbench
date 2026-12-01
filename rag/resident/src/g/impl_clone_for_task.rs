use crate::f::task::Task;
use crate::e::task_inner::TaskInner;
use std::clone::Clone;
use std::sync::Arc;

impl<D, T, E> Clone for Task<D, T, E> {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
        }
    }
}
