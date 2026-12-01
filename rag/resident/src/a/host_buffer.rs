use std::sync::Mutex;
use std::vec::Vec;

#[derive(Debug)]
pub(crate) struct HostBuffer {
    pub(crate) bytes: Mutex<Vec<u8>>,
    pub(crate) len: usize,
}
