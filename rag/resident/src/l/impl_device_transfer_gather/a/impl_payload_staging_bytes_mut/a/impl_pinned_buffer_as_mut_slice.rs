use crate::a::pinned_buffer::PinnedBuffer;
use std::slice::from_raw_parts_mut;

impl PinnedBuffer {
    pub(crate) fn as_mut_slice(&mut self) -> &mut [u8] {
        unsafe { from_raw_parts_mut(self.ptr.as_ptr(), self.len) }
    }
}
