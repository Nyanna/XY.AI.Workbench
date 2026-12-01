use std::sync::atomic::AtomicUsize;

pub(crate) static COUNTERModel: AtomicUsize = AtomicUsize::new(0);
