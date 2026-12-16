use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_transformer_model_encode::tests::fixture_transformer::FixtureTransformer;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::transformer_error::TransformerError;
use crate::b::transformer_model::TransformerModel;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_transformer_model_encode::tests::config_with::config_with;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_transformer_model_encode::tests::fixture_with_transformer::fixture_withTransformer;
use crate::a::device_kind::DeviceKind as DeviceClass;
use serde_json::json;
use std::option::Option::None;
use std::result::Result::Err;

#[test]
fn unknown_hidden_act_is_a_load_error() {
    let fx = fixture_withTransformer("", None, &config_with("hidden_act", json!("swish")));
    assert!(
        matches!(TransformerModel::load(& fx.desc, DeviceClass::Cpu),
        Err(TransformerError::Load { .. }))
    );
}
