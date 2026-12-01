use crate::a::ring::Ring;
use std::sync::Arc;

pub(crate) struct RingTx<T> {
    pub(crate) ring: Arc<Ring<T>>,
}
