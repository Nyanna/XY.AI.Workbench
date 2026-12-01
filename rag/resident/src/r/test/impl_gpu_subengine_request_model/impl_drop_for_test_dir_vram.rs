#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::test_dir_vram::TestDirVram;
use std::ops::Drop;

impl Drop for TestDirVram {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
