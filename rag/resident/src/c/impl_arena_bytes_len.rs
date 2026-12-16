use crate::b::arena_bytes::ArenaBytes;
use crate::a::pinned_buffer::PinnedBuffer;
use crate::b::arena_bytes::ArenaBytes::Ordinary;
use crate::b::arena_bytes::ArenaBytes::Pinned;

impl ArenaBytes<'_> {
    pub(crate) fn len(&self) -> usize {
        match self {
            Ordinary(bytes) => bytes.len(),
            Pinned(buffer) => buffer.len(),
        }
    }
}
