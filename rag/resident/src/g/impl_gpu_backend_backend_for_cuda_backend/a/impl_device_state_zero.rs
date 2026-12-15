use crate::b::device_state::DeviceState;
use crate::a::stream_owner_cuda::StreamOwnerCuda;
use crate::a::lock::lock;
use crate::a::text_cuda::textCuda;
use cudarc::driver::result as drv;
use cudarc::driver::result;
use std::result::Result;
use std::string::String;
use cudarc::driver::result::memset_d8_async;

impl DeviceState {
    pub(crate) fn zero(&self, dst: u64, len: usize) -> Result<(), String> {
        let _gate = lock(&self.gate);
        self.ctx.bind_to_thread().map_err(textCuda)?;
        unsafe { memset_d8_async(dst, 0, len, self.copy.raw) }.map_err(textCuda)?;
        self.copy.synchronize()
    }
}
