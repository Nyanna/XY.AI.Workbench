use crate::b::device_state::DeviceState;
use crate::a::stream_owner_cuda::StreamOwnerCuda;
use crate::a::lock::lock;
use crate::a::text_cuda::textCuda;
use cudarc::driver::result as drv;
use cudarc::driver::result;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use cudarc::driver::result::memcpy_dtoh_async;

impl DeviceState {
    pub(crate) fn copy_out(&self, src: u64, out: &mut [u8]) -> Result<(), String> {
        if out.is_empty() {
            return Ok(());
        }
        let _gate = lock(&self.gate);
        self.ctx.bind_to_thread().map_err(textCuda)?;
        unsafe { memcpy_dtoh_async(out, src, self.copy.raw) }.map_err(textCuda)?;
        self.copy.synchronize()
    }
}
