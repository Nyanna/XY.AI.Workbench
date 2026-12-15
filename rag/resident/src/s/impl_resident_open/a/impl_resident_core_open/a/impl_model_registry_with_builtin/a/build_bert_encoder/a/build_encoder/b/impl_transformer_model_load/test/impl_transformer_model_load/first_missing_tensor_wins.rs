use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::fixture_transformer::FixtureTransformer;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::transformer_error::TransformerError;
use crate::b::transformer_model::TransformerModel;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::config_json_transformer::config_jsonTransformer;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::fixture_with_transformer::fixture_withTransformer;
use crate::a::device_kind::DeviceKind as DeviceClass;
use std::option::Option::Some;
use std::string::ToString;

#[test]
fn first_missing_tensor_wins() {
    let fx = fixture_withTransformer("", Some("embeddings.word_embeddings.weight"), &config_jsonTransformer());
    assert_eq!(
        TransformerModel::load(& fx.desc, DeviceClass::CpuKind).err(),
        Some(TransformerError::WeightNameMismatch { name :
        "embeddings.word_embeddings.weight".to_string() })
    );
}
