use std::sync::Mutex;
use std::vec::Vec;

#[derive(Debug)]
pub(crate) struct MemBackendCpu(pub(crate) Mutex<Vec<u8>>);
