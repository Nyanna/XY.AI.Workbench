use crate::a::shared_bytes::SharedBytes;
use std::convert::From;
use std::sync::Arc;

impl From<&[u8]> for SharedBytes {
    fn from(bytes: &[u8]) -> Self {
        SharedBytes(Arc::from(bytes))
    }
}
