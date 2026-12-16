use crate::r::impl_batch_runner_for_encode_runner::b::impl_cpu_context_encode::c::impl_encoder_encode_async::a::impl_transformer_model_encode::tests::config_json_transformer::config_jsonTransformer;
use std::ops::IndexMut;

pub(crate) fn config_with(key: &str, value: serde_json::Value) -> serde_json::Value {
    let mut c = config_jsonTransformer();
    c[key] = value;
    c
}
