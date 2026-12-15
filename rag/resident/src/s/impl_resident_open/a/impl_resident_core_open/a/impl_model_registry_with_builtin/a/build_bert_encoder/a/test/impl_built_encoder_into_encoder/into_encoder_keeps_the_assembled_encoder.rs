use crate::d::built_encoder::BuiltEncoder;
use crate::a::d_type::DTypeD;
use crate::c::encoder::Encoder;
use crate::a::encoder_build_error::EncoderBuildError;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::fixture_encoder::FixtureEncoder;
use crate::c::model_descriptor::ModelDescriptor;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::build_encoder::build_encoder;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::plain_encoder::plainEncoder;
use crate::a::device_kind::DeviceKind as DeviceClass;
use crate::a::device_kind::DeviceKind::CpuKind;

#[test]
fn into_encoder_keeps_the_assembled_encoder() {
    let fx = plainEncoder();
    let encoder = build_encoder(&fx.desc, CpuKind).unwrap().into_encoder();
    assert_eq!(encoder.output_dim(), fx.desc.dimension);
    assert_eq!(encoder.storage_dtype(), DTypeD::F32);
}
