use crate::b::compute_path::ComputePath;
use std::sync::atomic::AtomicUsize;

pub(crate) struct TestPolicy {
    pub(crate) calls: AtomicUsize,
    pub(crate) answer: ComputePath,
}
