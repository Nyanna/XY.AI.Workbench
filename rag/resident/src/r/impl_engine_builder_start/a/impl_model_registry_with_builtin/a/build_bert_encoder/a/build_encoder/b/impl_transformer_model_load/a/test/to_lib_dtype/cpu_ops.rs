use std::default::Default;
use std::sync::atomic::AtomicUsize;

#[derive(Default)]
pub(crate) struct CpuOps {
    pub(crate) matmuls: AtomicUsize,
    pub(crate) max_elems: AtomicUsize,
}
