use std::sync::atomic::AtomicU64;

pub(crate) static DIRSDriverLoader: AtomicU64 = AtomicU64::new(0);
