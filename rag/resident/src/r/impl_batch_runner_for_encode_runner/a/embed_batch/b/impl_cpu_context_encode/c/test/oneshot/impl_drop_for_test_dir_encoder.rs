use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::oneshot::tests::test_dir_encoder::TestDirEncoder;
use std::fs::remove_dir_all;
use std::ops::Drop;

impl Drop for TestDirEncoder {
    fn drop(&mut self) {
        let _ = remove_dir_all(&self.0);
    }
}
