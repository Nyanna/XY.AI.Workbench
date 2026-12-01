use crate::a::pinned_buffer::PinnedBuffer;
use std::marker::Send;

unsafe impl Send for PinnedBuffer {}
