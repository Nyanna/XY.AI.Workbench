use crate::a::cu_event_cuda::CuEventCuda;
use crate::b::device_state::DeviceState;
use crate::a::stream_owner_cuda::StreamOwnerCuda;
use crate::a::lock::lock;
use crate::a::text_cuda::textCuda;
use cudarc::driver::result as drv;
use cudarc::driver::result;
use std::result::Result;
use std::string::String;
use cudarc::driver::result::memcpy_htod_async;

impl DeviceState {
    pub(crate) fn copy_in_visible(&self, dst: u64, bytes: &[u8]) -> Result<CuEventCuda, String> {
        let _gate = lock(&self.gate);
        self.ctx.bind_to_thread().map_err(textCuda)?;
        if !bytes.is_empty() {
            unsafe { memcpy_htod_async(dst, bytes, self.copy.raw) }.map_err(textCuda)?;
        }
        self.copy.record()
    }
}
