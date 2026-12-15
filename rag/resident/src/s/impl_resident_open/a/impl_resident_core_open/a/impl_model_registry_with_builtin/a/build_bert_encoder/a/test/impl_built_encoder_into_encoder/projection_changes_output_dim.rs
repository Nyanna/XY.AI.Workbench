use crate::d::built_encoder::BuiltEncoder;
use crate::c::encoder::Encoder;
use crate::a::encoder_build_error::EncoderBuildError;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::fixture_encoder::FixtureEncoder;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::hidden_encoder_build::HIDDENEncoderBuild;
use crate::c::model_descriptor::ModelDescriptor;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::proj_out::PROJ_OUT;
use crate::a::projection::Projection;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::build_encoder::build_encoder;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::with_projection::with_projection;
use crate::a::device_kind::DeviceKind as DeviceClass;
use crate::a::device_kind::DeviceKind::CpuKind;

#[test]
fn projection_changes_output_dim() {
    let fx = with_projection();
    let built = build_encoder(&fx.desc, CpuKind).unwrap();
    let p = built.projection().expect("projection");
    assert_eq!(p.input_dim(), HIDDENEncoderBuild);
    assert_eq!(p.output_dim(), PROJ_OUT);
    assert_eq!(built.encoder().output_dim(), PROJ_OUT);
    assert!(! built.is_multi_vector());
}
