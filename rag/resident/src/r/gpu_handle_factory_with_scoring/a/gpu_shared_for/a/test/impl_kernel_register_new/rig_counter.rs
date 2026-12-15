use std::sync::atomic::AtomicUsize;

pub(crate) static RIG_COUNTER: AtomicUsize = AtomicUsize::new(0);
