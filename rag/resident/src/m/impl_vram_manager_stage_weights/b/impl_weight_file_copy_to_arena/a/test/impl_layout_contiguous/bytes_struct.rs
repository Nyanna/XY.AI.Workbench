use std::sync::Mutex;
use std::vec::Vec;

#[derive(Debug)]
pub(crate) struct Bytes(pub(crate) Mutex<Vec<u8>>);
