use crate::b::buffer_align::BUFFER_ALIGN;
use crate::a::raw_buf::RawBuf;
use std::alloc::Layout;
use std::alloc::dealloc;
use std::ops::Drop;
use std::result::Result::Ok;

impl Drop for RawBuf {
    fn drop(&mut self) {
        if self.len == 0 {
            return;
        }
        if let Ok(layout) = Layout::from_size_align(self.len, BUFFER_ALIGN) {
            unsafe { dealloc(self.ptr.as_ptr(), layout) };
        }
    }
}
