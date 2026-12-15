use crate::d::built_encoder::BuiltEncoder;
use crate::a::d_type::DTypeD;
use crate::c::encoder::Encoder;
use crate::a::encoder_build_error::EncoderBuildError;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::fixture_encoder::FixtureEncoder;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::hidden_encoder_build::HIDDENEncoderBuild;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::projection::Projection;
use crate::b::transformer_model::TransformerModel;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::build_encoder::build_encoder;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::plain_encoder::plainEncoder;
use crate::a::device_kind::DeviceKind as DeviceClass;
use crate::a::device_kind::DeviceKind::CpuKind;

#[test]
fn plain_model_builds_without_projection() {
    let fx = plainEncoder();
    let built = build_encoder(&fx.desc, CpuKind).unwrap();
    assert!(built.projection().is_none());
    assert!(! built.is_multi_vector());
    assert_eq!(built.encoder().output_dim(), fx.desc.dimension);
    assert_eq!(built.encoder().storage_dtype(), DTypeD::F32);
    assert_eq!(built.storage_dtype(), DTypeD::F32);
    assert_eq!(built.device_class(), DeviceClass::CpuKind);
    assert_eq!(built.compute_dtype(), fx.desc.compute_dtype(DeviceClass::CpuKind));
    assert_eq!(built.compute_dtype(), built.model().compute_dtype());
    assert_eq!(built.model().dimension(), HIDDENEncoderBuild);
}
