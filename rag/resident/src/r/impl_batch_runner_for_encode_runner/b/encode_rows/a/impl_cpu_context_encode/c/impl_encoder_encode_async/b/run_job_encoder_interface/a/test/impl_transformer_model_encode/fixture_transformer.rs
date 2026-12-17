use crate::c::model_descriptor::ModelDescriptor;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_transformer_model_encode::tests::test_dir_transformer::TestDirTransformer;

pub(crate) struct FixtureTransformer {
    pub(crate) _dir: TestDirTransformer,
    pub(crate) desc: ModelDescriptor,
}
