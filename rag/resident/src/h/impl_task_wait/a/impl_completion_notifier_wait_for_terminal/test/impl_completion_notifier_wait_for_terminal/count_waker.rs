use std::sync::atomic::AtomicUsize;

pub(crate) struct CountWaker(pub(crate) AtomicUsize);
