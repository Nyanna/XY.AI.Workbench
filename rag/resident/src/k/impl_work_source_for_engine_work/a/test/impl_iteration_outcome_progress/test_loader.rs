use parking_lot::Mutex;
use std::sync::Arc;
use std::vec::Vec;

pub(crate) struct TestLoader {
    pub(crate) capacity: usize,
    pub(crate) fail: bool,
    pub(crate) log: Arc<Mutex<Vec<u32>>>,
}
