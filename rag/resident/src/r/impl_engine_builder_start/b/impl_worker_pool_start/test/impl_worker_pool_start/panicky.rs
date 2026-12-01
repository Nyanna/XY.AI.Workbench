use std::sync::atomic::AtomicU64;

pub(crate) struct Panicky {
    pub(crate) calls: AtomicU64,
}
