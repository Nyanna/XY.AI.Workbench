use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::config_json_transformer::config_jsonTransformer;
use std::ops::IndexMut;
use serde_json::Value;

pub(crate) fn config_with(key: &str, value: Value) -> Value {
    let mut c = config_jsonTransformer();
    c[key] = value;
    c
}
