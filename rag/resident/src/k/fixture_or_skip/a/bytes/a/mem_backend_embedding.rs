use std::option::Option;
use std::string::String;
use std::sync::Mutex;
use std::sync::atomic::AtomicUsize;
use std::vec::Vec;

#[derive(Debug)]
pub(crate) struct MemBackendEmbedding {
    pub(crate) data: Mutex<Vec<u8>>,
    pub(crate) writes: AtomicUsize,
    pub(crate) fail: Option<String>,
}

#[cfg(test)]
#[path = "test/mem_backend_embedding.rs"]
mod tests;
