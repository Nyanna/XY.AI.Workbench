use std::sync::atomic::AtomicI64;

pub(crate) struct CountingSink {
    pub(crate) remaining: AtomicI64,
}
