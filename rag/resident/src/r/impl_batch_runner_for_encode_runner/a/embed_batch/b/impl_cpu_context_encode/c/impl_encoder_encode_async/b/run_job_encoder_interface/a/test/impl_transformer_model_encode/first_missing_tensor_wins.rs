use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_transformer_model_encode::tests::fixture_transformer::FixtureTransformer;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::transformer_error::TransformerError;
use crate::b::transformer_model::TransformerModel;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_transformer_model_encode::tests::config_json_transformer::config_jsonTransformer;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_transformer_model_encode::tests::fixture_with_transformer::fixture_withTransformer;
use crate::a::device_kind::DeviceKind as DeviceClass;
use std::option::Option::Some;
use std::string::ToString;

#[test]
fn first_missing_tensor_wins() {
    let fx = fixture_withTransformer("", Some("embeddings.word_embeddings.weight"), &config_jsonTransformer());
    assert_eq!(
        TransformerModel::load(& fx.desc, DeviceClass::Cpu).err(),
        Some(TransformerError::WeightNameMismatch { name :
        "embeddings.word_embeddings.weight".to_string() })
    );
}
