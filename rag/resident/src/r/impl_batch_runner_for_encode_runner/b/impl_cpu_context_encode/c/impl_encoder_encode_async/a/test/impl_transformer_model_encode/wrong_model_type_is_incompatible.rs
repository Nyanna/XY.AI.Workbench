use crate::r::impl_batch_runner_for_encode_runner::b::impl_cpu_context_encode::c::impl_encoder_encode_async::a::impl_transformer_model_encode::tests::fixture_transformer::FixtureTransformer;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::transformer_error::TransformerError;
use crate::b::transformer_model::TransformerModel;
use crate::r::impl_batch_runner_for_encode_runner::b::impl_cpu_context_encode::c::impl_encoder_encode_async::a::impl_transformer_model_encode::tests::config_with::config_with;
use crate::r::impl_batch_runner_for_encode_runner::b::impl_cpu_context_encode::c::impl_encoder_encode_async::a::impl_transformer_model_encode::tests::fixture_with_transformer::fixture_withTransformer;
use crate::a::device_kind::DeviceKind as DeviceClass;
use serde_json::json;
use std::option::Option::None;
use std::result::Result::Err;

#[test]
fn wrong_model_type_is_incompatible() {
    let fx = fixture_withTransformer("", None, &config_with("model_type", json!("xlm-roberta")));
    match TransformerModel::load(&fx.desc, DeviceClass::Cpu) {
        Err(TransformerError::Incompatible { reason }) => {
            assert!(reason.contains("xlm-roberta"), "{reason}");
            assert!(reason.contains("bert"), "{reason}");
        }
        other => panic!("unexpected: {:?}", other.err()),
    }
}
