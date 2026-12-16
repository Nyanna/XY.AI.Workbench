use std::slice::from_raw_parts;
use crate::a::pinned_buffer::PinnedBuffer;

impl PinnedBuffer {
    pub(crate) fn as_slice(&self) -> &[u8] {
        unsafe { from_raw_parts(self.ptr.as_ptr(), self.len) }
    }
}
