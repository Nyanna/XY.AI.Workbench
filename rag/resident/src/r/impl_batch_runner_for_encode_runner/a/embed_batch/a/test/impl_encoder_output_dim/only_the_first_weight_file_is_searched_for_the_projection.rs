use crate::d::built_encoder::BuiltEncoder;
use crate::a::encoder_build_error::EncoderBuildError;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::fixture_encoder::FixtureEncoder;
use crate::c::model_descriptor::ModelDescriptor;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::test_dir_encoder_build::TestDirEncoderBuild;
use crate::g::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::build_encoder::build_encoder;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::with_projection::with_projection;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::write_safetensors_encoder::write_safetensorsEncoder;
use crate::a::device_kind::DeviceKind::Cpu;
use std::clone::Clone;
use std::convert::Into;
use std::ops::Index;

#[test]
fn only_the_first_weight_file_is_searched_for_the_projection() {
    let fx = with_projection();
    let mut desc = fx.desc.clone();
    let other = fx._dir.0.join("other.safetensors");
    write_safetensorsEncoder(&other, &[("x.weight".into(), vec![1], vec![0.0])]);
    let first = desc.weight_paths[0].clone();
    desc.weight_paths = vec![other, first];
    let err = build_encoder(&desc, Cpu).err().unwrap();
    assert!(matches!(err, EncoderBuildError::WeightNameMismatch { .. }), "{err:?}");
}
