use crate::d::built_encoder::BuiltEncoder;
use crate::a::d_type::DType;
use crate::c::encoder::Encoder;
use crate::a::encoder_build_error::EncoderBuildError;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::fixture_encoder::FixtureEncoder;
use crate::c::model_descriptor::ModelDescriptor;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::build_encoder::build_encoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::plain_encoder::plainEncoder;
use crate::a::device_kind::DeviceKind as DeviceClass;

#[test]
fn storage_dtype_comes_from_descriptor() {
    for dtype in [DType::F16, DType::BF16] {
        let mut fx = plainEncoder();
        fx.desc.storage_dtype = dtype;
        let built = build_encoder(&fx.desc, DeviceClass::Cpu).unwrap();
        assert_eq!(built.storage_dtype(), dtype);
        assert_eq!(built.encoder().storage_dtype(), dtype);
    }
}
