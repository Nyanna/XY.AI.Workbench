use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::fixture_encoder::FixtureEncoder;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::hidden_encoder_build::HIDDENEncoderBuild;
use crate::c::model_descriptor::ModelDescriptor;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::proj_name::PROJ_NAME;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::proj_out::PROJ_OUT;
use crate::a::projection_layer::ProjectionLayer;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::fixture_with_encoder::fixture_withEncoder;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::layer_encoder::layerEncoder;
use std::option::Option::None;

pub(crate) fn with_projection() -> FixtureEncoder {
    let mut fx = fixture_withEncoder(None, &[(PROJ_NAME, vec![PROJ_OUT, HIDDENEncoderBuild])]);
    fx.desc.projection_layers = vec![layerEncoder(PROJ_NAME)];
    fx
}
