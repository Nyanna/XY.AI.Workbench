use crate::d::built_encoder::BuiltEncoder;
use crate::a::encoder_build_error::EncoderBuildError;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::fixture_encoder::FixtureEncoder;
use crate::c::model_descriptor::ModelDescriptor;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::test_dir_encoder_build::TestDirEncoderBuild;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::build_encoder::build_encoder;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::with_projection::with_projection;
use crate::a::device_kind::DeviceKind as DeviceClass;
use std::clone::Clone;
use crate::a::device_kind::DeviceKind::CpuKind;
use std::fs::write;

#[test]
fn unreadable_first_weight_file_is_a_load_error() {
    let fx = with_projection();
    let mut desc = fx.desc.clone();
    let broken = fx._dir.0.join("broken.safetensors");
    write(&broken, b"abc").unwrap();
    desc.weight_paths = vec![broken];
    let err = build_encoder(&desc, CpuKind).err().unwrap();
    assert!(matches!(err, EncoderBuildError::Load { .. }), "{err:?}");
}
