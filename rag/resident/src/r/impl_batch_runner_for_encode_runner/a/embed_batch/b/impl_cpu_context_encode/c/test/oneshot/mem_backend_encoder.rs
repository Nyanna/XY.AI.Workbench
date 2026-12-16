use std::sync::Mutex;
use std::vec::Vec;

#[derive(Debug)]
pub(crate) struct MemBackendEncoder(pub(crate) Mutex<Vec<u8>>);
