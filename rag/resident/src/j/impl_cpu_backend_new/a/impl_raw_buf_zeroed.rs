use crate::b::buffer_align::BUFFER_ALIGN;
use crate::a::raw_buf::RawBuf;
use std::alloc::Layout;
use std::alloc::alloc_zeroed;
use std::option::Option::Some;
use std::option::Option;
use std::ptr::NonNull;

impl RawBuf {
    /// `None` if the memory cannot be obtained; never aborts.
    pub(crate) fn zeroed(len: usize) -> Option<RawBuf> {
        if len == 0 {
            return Some(RawBuf {
                ptr: NonNull::dangling(),
                len: 0,
            });
        }
        let layout = Layout::from_size_align(len, BUFFER_ALIGN).ok()?;
        let ptr = NonNull::new(unsafe { alloc_zeroed(layout) })?;
        Some(RawBuf { ptr, len })
    }
}

#[cfg(test)]
#[path = "test/impl_raw_buf_zeroed.rs"]
mod tests;
