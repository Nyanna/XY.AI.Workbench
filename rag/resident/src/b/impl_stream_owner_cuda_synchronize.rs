use cudarc::driver::result::stream::synchronize as stream_synchronize;
use crate::a::stream_owner_cuda::StreamOwnerCuda;
use crate::a::text_cuda::textCuda;
use cudarc::driver::result;
use std::result::Result;
use std::string::String;

impl StreamOwnerCuda {
    pub(crate) fn synchronize(&self) -> Result<(), String> {
        self.ctx.bind_to_thread().map_err(textCuda)?;
        unsafe { stream_synchronize(self.raw) }.map_err(textCuda)
    }
}
