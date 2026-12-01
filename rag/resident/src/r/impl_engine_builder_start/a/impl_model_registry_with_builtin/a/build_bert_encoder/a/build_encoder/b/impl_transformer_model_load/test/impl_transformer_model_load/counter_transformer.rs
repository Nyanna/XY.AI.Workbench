use std::sync::atomic::AtomicUsize;

pub(crate) static COUNTERTransformer: AtomicUsize = AtomicUsize::new(0);
