use crate::a::mapped_root::MappedRoot;
use crate::a::text_cuda::textCuda;
use cudarc::driver::CudaContext;
use cudarc::driver::result as drv;
use cudarc::driver::result;
use cudarc::driver::sys;
use std::clone::Clone;
use std::ptr::NonNull;
use std::ptr;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::sync::Arc;

impl MappedRoot {
    pub(crate) fn create(ctx: &Arc<CudaContext>) -> Result<MappedRoot, String> {
        ctx.bind_to_thread().map_err(textCuda)?;
        let raw = unsafe { drv::malloc_host(ROOT_BYTES, sys::CU_MEMHOSTALLOC_DEVICEMAP) }
            .map_err(textCuda)?;
        let mut dev: sys::CUdeviceptr = 0;
        if let Err(e) = unsafe { sys::cuMemHostGetDevicePointer_v2(&mut dev, raw, 0) }
            .result()
        {
            let _ = unsafe { drv::free_host(raw) };
            return Err(textCuda(e));
        }
        let host = NonNull::new(raw.cast::<u8>()).ok_or("null host allocation")?;
        unsafe { ptr::write_bytes(host.as_ptr(), 0, ROOT_BYTES) };
        Ok(MappedRoot {
            ctx: Arc::clone(ctx),
            host,
            dev,
        })
    }
}

pub(crate) const ROOT_BYTES: usize = 64;
