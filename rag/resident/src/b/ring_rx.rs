use crate::a::ring::Ring;
use std::sync::Arc;

pub(crate) struct RingRx<T> {
    pub(crate) ring: Arc<Ring<T>>,
}
