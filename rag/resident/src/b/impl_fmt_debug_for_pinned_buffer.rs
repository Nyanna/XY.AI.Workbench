use crate::a::pinned_buffer::PinnedBuffer;
use std::fmt;

impl fmt::Debug for PinnedBuffer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PinnedBuffer").field("len", &self.len).finish()
    }
}
