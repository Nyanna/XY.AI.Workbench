use std::sync::Mutex;
use std::sync::atomic::AtomicUsize;
use std::vec::Vec;

#[derive(Debug)]
pub(crate) struct CountingMaterialization {
    pub(crate) data: Mutex<Vec<u8>>,
    pub(crate) reads: AtomicUsize,
    pub(crate) fail: bool,
}
