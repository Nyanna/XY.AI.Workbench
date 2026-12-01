use crate::a::pinned_buffer::PinnedBuffer;
use std::option::Option::None;
use std::ptr::NonNull;

impl PinnedBuffer {
    pub(crate) fn empty() -> PinnedBuffer {
        PinnedBuffer {
            ptr: NonNull::dangling(),
            len: 0,
            ctx: None,
        }
    }
}
