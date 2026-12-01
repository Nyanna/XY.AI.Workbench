use crate::a::pinned_buffer::PinnedBuffer;
use std::marker::Sync;

unsafe impl Sync for PinnedBuffer {}
