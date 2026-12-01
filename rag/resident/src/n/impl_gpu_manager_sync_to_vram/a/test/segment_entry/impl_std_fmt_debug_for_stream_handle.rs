#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::stream_handle::StreamHandle;

impl std::fmt::Debug for StreamHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            write!(f, "StreamHandle({:p})", self.raw)
        }
}
