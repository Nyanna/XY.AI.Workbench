use crate::r::impl_batch_runner_for_encode_runner::a::impl_encoder_output_dim::tests::counter_encoder_build::COUNTEREncoderBuild;
use crate::r::impl_batch_runner_for_encode_runner::a::impl_encoder_output_dim::tests::test_dir_encoder_build::TestDirEncoderBuild;
use std::sync::atomic::Ordering;

impl TestDirEncoderBuild {
    pub(crate) fn new() -> TestDirEncoderBuild {
        let n = COUNTEREncoderBuild.fetch_add(1, Ordering::SeqCst);
        let path = std::env::temp_dir()
            .join(format!("encoder_build_{}_{n}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        TestDirEncoderBuild(path)
    }
}
