use crate::b::payload_staging::PayloadStaging;
use crate::a::pinned_buffer::PinnedBuffer;

impl PayloadStaging {
    pub(crate) fn bytes_mut(&mut self) -> &mut [u8] {
        match self {
            PayloadStaging::Heap(bytes) => bytes,
            PayloadStaging::Pinned(buffer) => buffer.as_mut_slice(),
        }
    }
}
