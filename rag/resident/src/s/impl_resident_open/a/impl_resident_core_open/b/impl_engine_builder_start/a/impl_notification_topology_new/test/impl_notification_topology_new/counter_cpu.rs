use std::sync::atomic::AtomicUsize;

pub(crate) static COUNTERCpu: AtomicUsize = AtomicUsize::new(0);
