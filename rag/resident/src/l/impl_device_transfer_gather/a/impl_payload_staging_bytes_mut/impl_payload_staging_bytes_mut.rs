use crate::b::payload_staging::PayloadStaging::Heap;
use crate::b::payload_staging::PayloadStaging::Pinned;
use crate::b::payload_staging::PayloadStaging;
use crate::a::pinned_buffer::PinnedBuffer;

impl PayloadStaging {
    pub(crate) fn bytes_mut(&mut self) -> &mut [u8] {
        match self {
            Heap(bytes) => bytes,
            Pinned(buffer) => buffer.as_mut_slice(),
        }
    }
}
