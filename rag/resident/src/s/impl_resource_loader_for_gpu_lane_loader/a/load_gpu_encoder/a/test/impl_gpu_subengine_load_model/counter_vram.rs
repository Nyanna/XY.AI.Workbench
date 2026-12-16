use std::sync::atomic::AtomicUsize;

pub(crate) static COUNTERVram: AtomicUsize = AtomicUsize::new(0);
