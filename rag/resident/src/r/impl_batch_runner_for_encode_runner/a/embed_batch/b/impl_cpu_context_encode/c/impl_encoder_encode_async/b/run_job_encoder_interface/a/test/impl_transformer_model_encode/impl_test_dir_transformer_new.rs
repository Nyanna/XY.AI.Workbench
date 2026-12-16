use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_transformer_model_encode::tests::counter_transformer::COUNTERTransformer;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_transformer_model_encode::tests::test_dir_transformer::TestDirTransformer;
use std::env::temp_dir;
use std::fs::create_dir_all;
use std::sync::atomic::Ordering::SeqCst;

impl TestDirTransformer {
    pub(crate) fn new() -> TestDirTransformer {
        let n = COUNTERTransformer.fetch_add(1, SeqCst);
        let path = temp_dir()
            .join(format!("transformer_model_{}_{n}", std::process::id()));
        create_dir_all(&path).unwrap();
        TestDirTransformer(path)
    }
}
