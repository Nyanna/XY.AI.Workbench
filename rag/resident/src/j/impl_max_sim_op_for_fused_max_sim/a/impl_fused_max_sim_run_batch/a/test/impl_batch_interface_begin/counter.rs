use std::default::Default;
use std::sync::atomic::AtomicU64;

#[derive(Debug, Default)]
pub(crate) struct Counter(pub(crate) AtomicU64);
