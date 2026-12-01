#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::test_dir_subengine::TestDirSubengine;
use std::ops::Drop;

impl Drop for TestDirSubengine {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
