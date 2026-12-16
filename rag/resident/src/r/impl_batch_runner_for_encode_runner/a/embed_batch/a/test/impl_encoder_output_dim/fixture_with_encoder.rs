use crate::a::d_type_d::DTypeD;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::fixture_encoder::FixtureEncoder;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::hidden_encoder_build::HIDDENEncoderBuild;
use crate::c::model_descriptor::ModelDescriptor;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::seq_encoder_build::SEQEncoderBuild;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::test_dir_encoder_build::TestDirEncoderBuild;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::config_json_encoder::config_jsonEncoder;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::weights_encoder::weightsEncoder;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::write_safetensors_encoder::write_safetensorsEncoder;
use std::fs::write;
use std::option::Option;
use std::string::ToString;
use std::vec::Vec;

pub(crate) fn fixture_withEncoder(omit: Option<&str>, extra: &[(&str, Vec<usize>)]) -> FixtureEncoder {
    let dir = TestDirEncoderBuild::new();
    write(dir.0.join("config.json"), config_jsonEncoder().to_string()).unwrap();
    write_safetensorsEncoder(&dir.0.join("model.safetensors"), &weightsEncoder(omit, extra));
    let mut desc = ModelDescriptor::e5_small_default(&dir.0, DTypeD::F32);
    desc.dimension = HIDDENEncoderBuild;
    desc.max_seq_len = SEQEncoderBuild;
    FixtureEncoder { _dir: dir, desc }
}
