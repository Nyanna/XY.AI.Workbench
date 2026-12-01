use crate::a::pinned_buffer::PinnedBuffer;
use std::clone::Clone;
use std::marker::Copy;

/// Bytes of an index range in host memory.
#[derive(Clone, Copy, Debug)]
pub(crate) enum ArenaBytes<'a> {
    Ordinary(&'a [u8]),
    Pinned(&'a PinnedBuffer),
}
