#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::dev_buf::DevBuf;

impl DevBuf {
    pub(crate) fn addr(&self) -> u64 {
            self.ptr as u64
        }
}
