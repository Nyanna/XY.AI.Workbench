use crate::a::pinned_buffer::PinnedBuffer;

impl PinnedBuffer {
    pub(crate) fn is_empty(&self) -> bool {
        self.len == 0
    }
}
