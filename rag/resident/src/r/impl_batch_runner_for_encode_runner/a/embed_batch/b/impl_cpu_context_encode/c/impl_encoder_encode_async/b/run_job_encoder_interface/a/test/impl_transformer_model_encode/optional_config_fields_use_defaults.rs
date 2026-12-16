use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_transformer_model_encode::tests::fixture_transformer::FixtureTransformer;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_transformer_model_encode::tests::hidden_transformer::HIDDENTransformer;
use crate::a::transformer_error::TransformerError;
use crate::b::transformer_model::TransformerModel;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_transformer_model_encode::tests::config_json_transformer::config_jsonTransformer;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_transformer_model_encode::tests::fixture_with_transformer::fixture_withTransformer;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_transformer_model_encode::tests::inputs_transformer::inputsTransformer;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_transformer_model_encode::tests::load_cpu::load_cpu;
use std::option::Option::None;

#[test]
fn optional_config_fields_use_defaults() {
    let mut config = config_jsonTransformer();
    let obj = config.as_object_mut().unwrap();
    obj.remove("hidden_act");
    obj.remove("layer_norm_eps");
    obj.remove("type_vocab_size");
    let fx = fixture_withTransformer("", None, &config);
    let model = load_cpu(&fx);
    let (ids, mask) = inputsTransformer(1, 4);
    assert_eq!(model.encode(& ids, & mask, 1, 4).unwrap().len(), 4 * HIDDENTransformer);
}
