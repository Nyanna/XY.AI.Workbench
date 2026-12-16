use std::slice::from_raw_parts;
use crate::a::raw_buf::RawBuf;

impl RawBuf {
    pub(crate) fn as_slice(&self) -> &[u8] {
        if self.len == 0 {
            return &[];
        }
        unsafe { from_raw_parts(self.ptr.as_ptr(), self.len) }
    }
}
