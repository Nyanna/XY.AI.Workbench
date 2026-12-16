use crate::a::pinned_buffer::PinnedBuffer;

impl PinnedBuffer {
    pub(crate) fn as_mut_slice(&mut self) -> &mut [u8] {
        unsafe { std::slice::from_raw_parts_mut(self.ptr.as_ptr(), self.len) }
    }
}
