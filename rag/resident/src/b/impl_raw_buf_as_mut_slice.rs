use std::slice::from_raw_parts_mut;
use crate::a::raw_buf::RawBuf;

impl RawBuf {
    pub(crate) fn as_mut_slice(&mut self) -> &mut [u8] {
        if self.len == 0 {
            return &mut [];
        }
        unsafe { from_raw_parts_mut(self.ptr.as_ptr(), self.len) }
    }
}
