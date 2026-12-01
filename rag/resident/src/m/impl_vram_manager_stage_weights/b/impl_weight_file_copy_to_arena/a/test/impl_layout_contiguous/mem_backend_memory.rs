use std::option::Option;
use std::string::String;
use std::sync::Mutex;
use std::sync::atomic::AtomicUsize;
use std::vec::Vec;

#[derive(Debug)]
pub(crate) struct MemBackendMemory {
    pub(crate) bytes: Mutex<Vec<u8>>,
    pub(crate) calls: AtomicUsize,
    pub(crate) fail: Option<String>,
}
