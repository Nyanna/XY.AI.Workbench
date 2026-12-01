use std::sync::Mutex;
use std::vec::Vec;

#[derive(Debug)]
pub(crate) struct VecBackend {
    pub(crate) data: Mutex<Vec<u8>>,
}
