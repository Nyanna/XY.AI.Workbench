#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::stream_handle::StreamHandle;
use cudarc::driver::result as drv;
use cudarc::driver::result;
use std::ops::Drop;

impl Drop for StreamHandle {
    fn drop(&mut self) {
            if self.ctx.bind_to_thread().is_ok() {
                let _ = unsafe { drv::stream::destroy(self.raw) };
            }
        }
}
