use crate::a::pinned_buffer::PinnedBuffer;
use std::clone::Clone;
use std::marker::Copy;

/// Host-side source of an upload.
#[derive(Clone, Copy, Debug)]
pub(crate) enum HostSource<'a> {
    Pageable(&'a [u8]),
    Pinned(&'a PinnedBuffer),
}
