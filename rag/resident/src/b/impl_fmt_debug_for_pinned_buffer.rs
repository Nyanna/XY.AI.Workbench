use crate::a::pinned_buffer::PinnedBuffer;
use std::fmt;
use std::fmt::Debug;
use std::fmt::Formatter;
use std::fmt::Result;

impl Debug for PinnedBuffer {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        f.debug_struct("PinnedBuffer").field("len", &self.len).finish()
    }
}
