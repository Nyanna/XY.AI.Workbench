use crate::a::d_type_d::DTypeD;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_transformer_model_encode::tests::fixture_transformer::FixtureTransformer;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_transformer_model_encode::tests::hidden_transformer::HIDDENTransformer;
use crate::c::model_descriptor::ModelDescriptor;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_transformer_model_encode::tests::seq_transformer::SEQTransformer;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_transformer_model_encode::tests::test_dir_transformer::TestDirTransformer;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_transformer_model_encode::tests::weights_transformer::weightsTransformer;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_transformer_model_encode::tests::write_safetensors_transformer::write_safetensorsTransformer;
use serde_json::Value;
use std::fs::write;
use std::option::Option;
use std::string::ToString;

pub(crate) fn fixture_withTransformer(
    prefix: &str,
    omit: Option<&str>,
    config: &Value,
) -> FixtureTransformer {
    let dir = TestDirTransformer::new();
    write(dir.0.join("config.json"), config.to_string()).unwrap();
    write_safetensorsTransformer(&dir.0.join("model.safetensors"), &weightsTransformer(prefix, omit));
    let mut desc = ModelDescriptor::e5_small_default(&dir.0, DTypeD::F32);
    desc.dimension = HIDDENTransformer;
    desc.max_seq_len = SEQTransformer;
    FixtureTransformer { _dir: dir, desc }
}
