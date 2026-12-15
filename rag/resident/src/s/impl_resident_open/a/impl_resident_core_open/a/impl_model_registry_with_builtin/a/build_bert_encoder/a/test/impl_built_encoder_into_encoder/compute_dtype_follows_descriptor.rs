use crate::d::built_encoder::BuiltEncoder;
use crate::b::compute_d_types::ComputeDTypes;
use crate::a::d_type::DTypeD;
use crate::a::encoder_build_error::EncoderBuildError;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::fixture_encoder::FixtureEncoder;
use crate::c::model_descriptor::ModelDescriptor;
use crate::b::transformer_model::TransformerModel;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::build_encoder::build_encoder;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::plain_encoder::plainEncoder;
use crate::a::device_kind::DeviceKind as DeviceClass;
use crate::a::device_kind::DeviceKind::CpuKind;

#[test]
fn compute_dtype_follows_descriptor() {
    let mut fx = plainEncoder();
    fx.desc.compute_dtypes = ComputeDTypes {
        cpu: DTypeD::F16,
        gpu: DTypeD::F32,
    };
    let built = build_encoder(&fx.desc, CpuKind).unwrap();
    assert_eq!(built.compute_dtype(), DTypeD::F16);
    assert_eq!(built.model().compute_dtype(), DTypeD::F16);
}
