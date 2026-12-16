use crate::c::model_descriptor::ModelDescriptor;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::test_dir_encoder_build::TestDirEncoderBuild;

pub(crate) struct FixtureEncoder {
    pub(crate) _dir: TestDirEncoderBuild,
    pub(crate) desc: ModelDescriptor,
}
