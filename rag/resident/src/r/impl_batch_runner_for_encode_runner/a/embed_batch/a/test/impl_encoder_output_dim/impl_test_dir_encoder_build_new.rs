use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::counter_encoder_build::COUNTEREncoderBuild;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::test_dir_encoder_build::TestDirEncoderBuild;
use std::env::temp_dir;
use std::fs::create_dir_all;
use std::sync::atomic::Ordering::SeqCst;

impl TestDirEncoderBuild {
    pub(crate) fn new() -> TestDirEncoderBuild {
        let n = COUNTEREncoderBuild.fetch_add(1, SeqCst);
        let path = temp_dir()
            .join(format!("encoder_build_{}_{n}", std::process::id()));
        create_dir_all(&path).unwrap();
        TestDirEncoderBuild(path)
    }
}
