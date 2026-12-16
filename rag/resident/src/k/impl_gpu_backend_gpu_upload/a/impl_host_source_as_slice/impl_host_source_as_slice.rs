use crate::b::host_source::HostSource::Pageable;
use crate::b::host_source::HostSource::Pinned;
use crate::b::host_source::HostSource;
use crate::a::pinned_buffer::PinnedBuffer;

impl HostSource<'_> {
    pub(crate) fn as_slice(&self) -> &[u8] {
        match self {
            Pageable(s) => s,
            Pinned(p) => p.as_slice(),
        }
    }
}
