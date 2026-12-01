use crate::a::pinned_buffer::PinnedBuffer;
use std::boxed::Box;

pub(crate) enum PayloadStaging {
    Heap(Box<[u8]>),
    Pinned(PinnedBuffer),
}
