use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_transformer_model_encode::tests::fixture_transformer::FixtureTransformer;
use crate::c::model_descriptor::ModelDescriptor;
use crate::b::transformer_model::TransformerModel;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_transformer_model_encode::tests::config_json_transformer::config_jsonTransformer;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_transformer_model_encode::tests::config_with::config_with;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_transformer_model_encode::tests::fixture_transformer_fn::fixtureTransformer;
use crate::a::device_kind::DeviceKind::Cpu;
use crate::a::transformer_error::TransformerError::Load;
use serde_json::json;
use std::fs::write;
use std::result::Result::Err;
use std::string::ToString;

#[test]
fn invalid_json_and_missing_fields_are_load_errors() {
    let fx = fixtureTransformer();
    write(&fx.desc.config_path, "{ not json").unwrap();
    assert!(
        matches!(TransformerModel::load(& fx.desc, Cpu),
        Err(Load { .. }))
    );
    let mut config = config_jsonTransformer();
    config.as_object_mut().unwrap().remove("intermediate_size");
    write(&fx.desc.config_path, config.to_string()).unwrap();
    match TransformerModel::load(&fx.desc, Cpu) {
        Err(Load { reason }) => {
            assert!(reason.contains("intermediate_size"))
        }
        other => panic!("unexpected: {:?}", other.err()),
    }
    write(
            &fx.desc.config_path,
            config_with("vocab_size", json!("x")).to_string(),
        )
        .unwrap();
    assert!(
        matches!(TransformerModel::load(& fx.desc, Cpu),
        Err(Load { .. }))
    );
}
