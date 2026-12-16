use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_transformer_model_encode::tests::test_dir_transformer::TestDirTransformer;
use std::fs::remove_dir_all;
use std::ops::Drop;

impl Drop for TestDirTransformer {
    fn drop(&mut self) {
        let _ = remove_dir_all(&self.0);
    }
}
