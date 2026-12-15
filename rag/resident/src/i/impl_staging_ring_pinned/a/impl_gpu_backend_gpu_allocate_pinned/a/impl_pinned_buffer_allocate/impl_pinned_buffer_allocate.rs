use crate::a::pinned_buffer::PinnedBuffer;
use crate::a::text_gpu::textGpu;
use cudarc::driver::CudaContext;
use cudarc::driver::result as drv;
use cudarc::driver::result;
use cudarc::driver::sys;
use std::clone::Clone;
use std::option::Option::Some;
use std::ptr::NonNull;
use std::ptr;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::sync::Arc;
use cudarc::driver::result::malloc_host;
use cudarc::driver::sys::CU_MEMHOSTALLOC_PORTABLE;

impl PinnedBuffer {
    pub(crate) fn allocate(ctx: &Arc<CudaContext>, len: usize) -> Result<PinnedBuffer, String> {
        if len == 0 {
            return Ok(PinnedBuffer::empty());
        }
        ctx.bind_to_thread().map_err(textGpu)?;
        let raw = unsafe { malloc_host(len, CU_MEMHOSTALLOC_PORTABLE) }
            .map_err(textGpu)?;
        let ptr = NonNull::new(raw.cast::<u8>())
            .ok_or_else(|| "null host allocation".to_string())?;
        unsafe { ptr::write_bytes(ptr.as_ptr(), 0, len) };
        Ok(PinnedBuffer {
            ptr,
            len,
            ctx: Some(Arc::clone(ctx)),
        })
    }
}
