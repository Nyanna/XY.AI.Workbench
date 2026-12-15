use crate::a::stream_owner_gpu::StreamOwnerGpu;
use crate::a::text_gpu::textGpu;
use cudarc::driver::CudaContext;
use cudarc::driver::result as drv;
use cudarc::driver::result::stream::StreamKind::NonBlocking;
use cudarc::driver::result;
use std::clone::Clone;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::sync::Arc;

impl StreamOwnerGpu {
    pub(crate) fn create(ctx: &Arc<CudaContext>) -> Result<Arc<StreamOwnerGpu>, String> {
        ctx.bind_to_thread().map_err(textGpu)?;
        let raw = drv::stream::create(NonBlocking)
            .map_err(textGpu)?;
        Ok(
            Arc::new(StreamOwnerGpu {
                ctx: Arc::clone(ctx),
                raw,
            }),
        )
    }
}
