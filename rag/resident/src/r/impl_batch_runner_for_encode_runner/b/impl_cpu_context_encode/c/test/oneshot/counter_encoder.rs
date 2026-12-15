use std::sync::atomic::AtomicUsize;

pub(crate) static COUNTEREncoder: AtomicUsize = AtomicUsize::new(0);
