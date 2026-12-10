use std::sync::Mutex;
use std::vec::Vec;

#[derive(Debug)]
pub(crate) struct MemBackendWeight(pub(crate) Mutex<Vec<u8>>);
