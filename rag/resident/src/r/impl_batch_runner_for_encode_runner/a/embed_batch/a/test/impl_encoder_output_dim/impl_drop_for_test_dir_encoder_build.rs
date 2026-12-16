use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::test_dir_encoder_build::TestDirEncoderBuild;
use std::fs::remove_dir_all;
use std::ops::Drop;

impl Drop for TestDirEncoderBuild {
    fn drop(&mut self) {
        let _ = remove_dir_all(&self.0);
    }
}
