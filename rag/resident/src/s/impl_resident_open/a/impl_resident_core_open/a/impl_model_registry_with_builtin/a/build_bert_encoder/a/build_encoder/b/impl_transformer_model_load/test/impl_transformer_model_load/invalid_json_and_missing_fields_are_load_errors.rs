#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::fixture_transformer::FixtureTransformer;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::transformer_error::TransformerError;
use crate::b::transformer_model::TransformerModel;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::config_json_transformer::config_jsonTransformer;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::config_with::config_with;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::fixture_transformer_fn::fixtureTransformer;
use crate::a::device_kind::DeviceKind as DeviceClass;
use serde_json::json;
use std::result::Result::Err;
use std::string::ToString;

#[test]
fn invalid_json_and_missing_fields_are_load_errors() {
    let fx = fixtureTransformer();
    std::fs::write(&fx.desc.config_path, "{ not json").unwrap();
    assert!(
        matches!(TransformerModel::load(& fx.desc, DeviceClass::Cpu),
        Err(TransformerError::Load { .. }))
    );
    let mut config = config_jsonTransformer();
    config.as_object_mut().unwrap().remove("intermediate_size");
    std::fs::write(&fx.desc.config_path, config.to_string()).unwrap();
    match TransformerModel::load(&fx.desc, DeviceClass::Cpu) {
        Err(TransformerError::Load { reason }) => {
            assert!(reason.contains("intermediate_size"))
        }
        other => panic!("unexpected: {:?}", other.err()),
    }
    std::fs::write(
            &fx.desc.config_path,
            config_with("vocab_size", json!("x")).to_string(),
        )
        .unwrap();
    assert!(
        matches!(TransformerModel::load(& fx.desc, DeviceClass::Cpu),
        Err(TransformerError::Load { .. }))
    );
}
