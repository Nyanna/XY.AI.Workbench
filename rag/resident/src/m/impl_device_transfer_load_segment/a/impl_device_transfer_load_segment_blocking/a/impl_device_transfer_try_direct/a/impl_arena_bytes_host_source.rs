use crate::b::arena_bytes::ArenaBytes::Ordinary;
use crate::b::host_source::HostSource::Pageable;
use crate::b::arena_bytes::ArenaBytes;
use crate::b::host_source::HostSource;
use crate::a::pinned_buffer::PinnedBuffer;

impl ArenaBytes<'_> {
    pub(crate) fn host_source(&self) -> HostSource<'_> {
        match self {
            Ordinary(bytes) => Pageable(bytes),
            ArenaBytes::Pinned(buffer) => HostSource::Pinned(buffer),
        }
    }
}
