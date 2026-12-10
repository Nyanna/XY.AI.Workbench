use crate::d::built_encoder::BuiltEncoder;
use crate::a::encoder_build_error::EncoderBuildError;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::fixture_encoder::FixtureEncoder;
use crate::c::model_descriptor::ModelDescriptor;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::test_dir_encoder_build::TestDirEncoderBuild;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::build_encoder::build_encoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::with_projection::with_projection;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::write_safetensors_encoder::write_safetensorsEncoder;
use crate::a::device_kind::DeviceKind as DeviceClass;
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
    let err = build_encoder(&desc, DeviceClass::Cpu).err().unwrap();
    assert!(matches!(err, EncoderBuildError::WeightNameMismatch { .. }), "{err:?}");
}
