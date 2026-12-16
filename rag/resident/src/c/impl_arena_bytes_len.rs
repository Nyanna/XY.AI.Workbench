use crate::b::arena_bytes::ArenaBytes;
use crate::a::pinned_buffer::PinnedBuffer;

impl ArenaBytes<'_> {
    pub(crate) fn len(&self) -> usize {
        match self {
            ArenaBytes::Ordinary(bytes) => bytes.len(),
            ArenaBytes::Pinned(buffer) => buffer.len(),
        }
    }
}
