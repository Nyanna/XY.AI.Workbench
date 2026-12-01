#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::rig_gpu::RigGpu;
use std::ops::Drop;

impl<const DIM: usize> Drop for RigGpu<DIM> {
    fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.dir);
        }
}
