use crate::a::d_type_d::DTypeD;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_transformer_model_encode::tests::fixture_transformer::FixtureTransformer;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_transformer_model_encode::tests::hidden_transformer::HIDDENTransformer;
use crate::c::model_descriptor::ModelDescriptor;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_transformer_model_encode::tests::seq_transformer::SEQTransformer;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_transformer_model_encode::tests::test_dir_transformer::TestDirTransformer;
use crate::a::transformer_error::TransformerError;
use crate::b::transformer_model::TransformerModel;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_transformer_model_encode::tests::config_json_transformer::config_jsonTransformer;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_transformer_model_encode::tests::fixture_transformer_fn::fixtureTransformer;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_transformer_model_encode::tests::inputs_transformer::inputsTransformer;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_transformer_model_encode::tests::load_cpu::load_cpu;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_transformer_model_encode::tests::max_diff_transformer::max_diffTransformer;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_transformer_model_encode::tests::weights_transformer::weightsTransformer;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_transformer_model_encode::tests::write_safetensors_transformer::write_safetensorsTransformer;
use crate::a::device_kind::DeviceKind::Cpu;
use std::fs::write;
use std::option::Option::None;
use std::string::ToString;

#[test]
fn tensors_may_be_spread_over_several_files() {
    let dir = TestDirTransformer::new();
    write(dir.0.join("config.json"), config_jsonTransformer().to_string()).unwrap();
    let all = weightsTransformer("", None);
    let (first, second) = all.split_at(all.len() / 2);
    write_safetensorsTransformer(&dir.0.join("a.safetensors"), first);
    write_safetensorsTransformer(&dir.0.join("b.safetensors"), second);
    let mut desc = ModelDescriptor::e5_small_default(&dir.0, DTypeD::F32);
    desc.dimension = HIDDENTransformer;
    desc.max_seq_len = SEQTransformer;
    desc.weight_paths = vec![dir.0.join("a.safetensors"), dir.0.join("b.safetensors")];
    let split = TransformerModel::load(&desc, Cpu).unwrap();
    let single = load_cpu(&fixtureTransformer());
    let (ids, mask) = inputsTransformer(2, 5);
    let a = split.encode(&ids, &mask, 2, 5).unwrap();
    let b = single.encode(&ids, &mask, 2, 5).unwrap();
    assert!(max_diffTransformer(& a, & b) < 1e-6);
}
