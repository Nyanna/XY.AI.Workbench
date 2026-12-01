use crate::b::host_source::HostSource;
use crate::a::pinned_buffer::PinnedBuffer;

impl HostSource<'_> {
    pub(crate) fn as_slice(&self) -> &[u8] {
        match self {
            HostSource::Pageable(s) => s,
            HostSource::Pinned(p) => p.as_slice(),
        }
    }
}
