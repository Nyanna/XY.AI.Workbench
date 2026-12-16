use std::sync::atomic::AtomicU64;

pub(crate) static RUNSGpu: AtomicU64 = AtomicU64::new(0);
