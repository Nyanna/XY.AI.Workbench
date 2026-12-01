use crate::a::shared_bytes::SharedBytes;
use std::ops::Deref;

impl Deref for SharedBytes {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        &self.0
    }
}
