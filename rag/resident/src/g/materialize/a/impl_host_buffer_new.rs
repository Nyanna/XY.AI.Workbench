use crate::a::host_buffer::HostBuffer;
use std::sync::Mutex;
use std::vec::Vec;

impl HostBuffer {
    pub(crate) fn new(bytes: Vec<u8>) -> HostBuffer {
        let len = bytes.len();
        HostBuffer {
            bytes: Mutex::new(bytes),
            len,
        }
    }
}

#[cfg(test)]
#[path = "test/impl_host_buffer_new.rs"]
mod tests;
