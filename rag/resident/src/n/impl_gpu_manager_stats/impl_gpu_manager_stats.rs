use crate::n::impl_gpu_manager_stats::a::gpu_index_stats::GpuIndexStats;
use crate::m::gpu_manager::GpuManager;

impl GpuManager {
    pub(crate) fn stats(&self) -> GpuIndexStats {
        GpuIndexStats {
            segments: self.segment_count(),
            resident_bytes: self.resident_bytes(),
            pending_updates: self.pending_updates(),
        }
    }
}
