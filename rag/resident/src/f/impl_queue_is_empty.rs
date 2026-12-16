use crate::d::queue::Queue;
use std::marker::Send;
use std::marker::Sync;

impl<M, P, R, E> Queue<M, P, R, E>
where
    M: Send + Sync + 'static,
    P: Send + 'static,
    R: Send + 'static,
    E: Send + 'static, {
    pub(crate) fn is_empty(&self) -> bool {
        self.len() == 0
    }
}
