use crate::d::built_encoder::BuiltEncoder;
use crate::a::encoder_build_error::EncoderBuildError;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::fixture_encoder::FixtureEncoder;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::projection::Projection;
use crate::b::transformer_model::TransformerModel;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::build_encoder::build_encoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::with_projection::with_projection;
use crate::a::device_kind::DeviceKind as DeviceClass;
use std::sync::Arc;

#[test]
fn built_encoder_shares_model_and_projection_with_encoder() {
    let fx = with_projection();
    let built = build_encoder(&fx.desc, DeviceClass::Cpu).unwrap();
    assert!(Arc::strong_count(built.model()) >= 2);
    assert!(Arc::strong_count(built.projection().unwrap()) >= 2);
}
