use crate::b::region_handle::RegionHandle;
use std::sync::Mutex;
use std::sync::atomic::AtomicUsize;
use std::vec::Vec;

pub(crate) struct MockIo {
    pub(crate) scores: Vec<f32>,
    pub(crate) next: AtomicUsize,
    pub(crate) uploads: AtomicUsize,
    pub(crate) alloc_bytes: Mutex<Vec<u64>>,
    pub(crate) released: Mutex<Vec<RegionHandle>>,
    pub(crate) fail_upload: bool,
    pub(crate) fail_alloc: bool,
}
