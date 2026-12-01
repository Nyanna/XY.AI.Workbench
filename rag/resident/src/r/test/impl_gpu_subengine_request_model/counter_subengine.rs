use std::sync::atomic::AtomicUsize;

pub(crate) static COUNTERSubengine: AtomicUsize = AtomicUsize::new(0);
