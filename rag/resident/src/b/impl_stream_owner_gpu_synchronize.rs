use cudarc::driver::result::stream::synchronize as stream_synchronize;
use crate::a::stream_owner_gpu::StreamOwnerGpu;
use crate::a::text_gpu::textGpu;
use cudarc::driver::result;
use std::result::Result;
use std::string::String;

impl StreamOwnerGpu {
    pub(crate) fn synchronize(&self) -> Result<(), String> {
        self.ctx.bind_to_thread().map_err(textGpu)?;
        unsafe { stream_synchronize(self.raw) }.map_err(textGpu)
    }
}
