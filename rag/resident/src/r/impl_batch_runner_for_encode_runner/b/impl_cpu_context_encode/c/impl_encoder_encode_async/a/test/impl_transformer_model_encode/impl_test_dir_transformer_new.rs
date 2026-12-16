use crate::r::impl_batch_runner_for_encode_runner::b::impl_cpu_context_encode::c::impl_encoder_encode_async::a::impl_transformer_model_encode::tests::counter_transformer::COUNTERTransformer;
use crate::r::impl_batch_runner_for_encode_runner::b::impl_cpu_context_encode::c::impl_encoder_encode_async::a::impl_transformer_model_encode::tests::test_dir_transformer::TestDirTransformer;
use std::sync::atomic::Ordering;

impl TestDirTransformer {
    pub(crate) fn new() -> TestDirTransformer {
        let n = COUNTERTransformer.fetch_add(1, Ordering::SeqCst);
        let path = std::env::temp_dir()
            .join(format!("transformer_model_{}_{n}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        TestDirTransformer(path)
    }
}
