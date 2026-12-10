use crate::a::encoder_build_error::EncoderBuildError;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::fixture_encoder::FixtureEncoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::hidden_encoder_build::HIDDENEncoderBuild;
use crate::c::model_descriptor::ModelDescriptor;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::proj_out::PROJ_OUT;
use crate::a::projection_layer::ProjectionLayer;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::expect_err_encoder::expect_errEncoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::fixture_with_encoder::fixture_withEncoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::incompatible_reason::incompatible_reason;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::layer_encoder::layerEncoder;
use std::option::Option::None;
use std::string::ToString;

#[test]
fn projection_input_must_match_model_dimension() {
    let mut fx = fixture_withEncoder(None, &[("wide.weight", vec![PROJ_OUT, HIDDENEncoderBuild + 1])]);
    fx.desc.projection_layers = vec![layerEncoder("wide.weight")];
    let reason = incompatible_reason(expect_errEncoder(&fx));
    assert!(reason.contains("inkompatibel"), "{reason}");
    assert!(reason.contains(& (HIDDENEncoderBuild + 1).to_string()), "{reason}");
    assert!(reason.contains(& HIDDENEncoderBuild.to_string()), "{reason}");
}
