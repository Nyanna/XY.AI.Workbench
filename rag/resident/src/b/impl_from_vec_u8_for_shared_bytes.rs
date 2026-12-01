use crate::a::shared_bytes::SharedBytes;
use std::convert::From;
use std::sync::Arc;
use std::vec::Vec;

impl From<Vec<u8>> for SharedBytes {
    fn from(bytes: Vec<u8>) -> Self {
        SharedBytes(Arc::from(bytes))
    }
}
