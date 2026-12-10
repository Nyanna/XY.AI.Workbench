use std::sync::atomic::AtomicUsize;

pub(crate) struct CountingWake(pub(crate) AtomicUsize);
