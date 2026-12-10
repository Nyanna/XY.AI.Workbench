use std::default::Default;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::AtomicUsize;

#[derive(Default)]
pub(crate) struct CountingWarmUp {
    pub(crate) calls: AtomicUsize,
    pub(crate) fail: AtomicBool,
}
