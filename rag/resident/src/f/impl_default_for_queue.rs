use crate::d::queue::Queue;
use std::default::Default;
use std::marker::Send;
use std::marker::Sync;

impl<M, P, R, E> Default for Queue<M, P, R, E>
where
    M: Send + Sync + 'static,
    P: Send + 'static,
    R: Send + 'static,
    E: Send + 'static, {
    fn default() -> Self {
        Self::new()
    }
}
