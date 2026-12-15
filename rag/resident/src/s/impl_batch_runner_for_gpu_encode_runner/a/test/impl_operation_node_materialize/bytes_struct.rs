use std::sync::Mutex;
use std::vec::Vec;

#[derive(Debug)]
pub(crate) struct BytesBytes(pub(crate) Mutex<Vec<u8>>);
