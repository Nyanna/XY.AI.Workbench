use std::sync::atomic::AtomicUsize;

pub(crate) static COUNTERCuda: AtomicUsize = AtomicUsize::new(0);
