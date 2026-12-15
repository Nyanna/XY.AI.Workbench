use crate::a::priority::Priority;
use crate::a::stream_owner_cuda::StreamOwnerCuda;
use crate::a::text_cuda::textCuda;
use cudarc::driver::CudaContext;
use cudarc::driver::sys::CUstream_flags_enum as CUstream_flags;
use cudarc::driver::sys;
use std::clone::Clone;
use std::ptr;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::sync::Arc;
use crate::a::priority::Priority::High;
use crate::a::priority::Priority::Low;
use crate::a::priority::Priority::Normal;
use cudarc::driver::sys::CUstream;
use cudarc::driver::sys::cuCtxGetStreamPriorityRange;
use cudarc::driver::sys::cuStreamCreateWithPriority;
use std::ptr::null_mut;

impl StreamOwnerCuda {
    pub(crate) fn create(
        ctx: &Arc<CudaContext>,
        priority: Priority,
    ) -> Result<Arc<StreamOwnerCuda>, String> {
        ctx.bind_to_thread().map_err(textCuda)?;
        let (mut least, mut greatest) = (0i32, 0i32);
        unsafe { cuCtxGetStreamPriorityRange(&mut least, &mut greatest) }
            .result()
            .map_err(textCuda)?;
        let level = match priority {
            High => greatest,
            Normal | Low => least,
        };
        let mut raw: CUstream = null_mut();
        unsafe {
            cuStreamCreateWithPriority(
                &mut raw,
                sys::CUstream_flags::CU_STREAM_NON_BLOCKING as u32,
                level,
            )
        }
            .result()
            .map_err(textCuda)?;
        Ok(
            Arc::new(StreamOwnerCuda {
                ctx: Arc::clone(ctx),
                raw,
            }),
        )
    }
}
