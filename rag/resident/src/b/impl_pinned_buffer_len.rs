use crate::a::pinned_buffer::PinnedBuffer;

impl PinnedBuffer {
    pub(crate) fn len(&self) -> usize {
        self.len
    }
}
