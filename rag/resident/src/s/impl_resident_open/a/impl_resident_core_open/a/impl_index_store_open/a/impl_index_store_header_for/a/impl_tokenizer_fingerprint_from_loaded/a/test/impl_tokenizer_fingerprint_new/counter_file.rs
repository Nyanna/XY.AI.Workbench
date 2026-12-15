use std::sync::atomic::AtomicUsize;

pub(crate) static COUNTERFile: AtomicUsize = AtomicUsize::new(0);
