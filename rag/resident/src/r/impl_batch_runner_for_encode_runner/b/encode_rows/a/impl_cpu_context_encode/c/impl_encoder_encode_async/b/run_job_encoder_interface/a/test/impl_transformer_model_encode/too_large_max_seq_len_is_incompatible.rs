use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_transformer_model_encode::tests::fixture_transformer::FixtureTransformer;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_transformer_model_encode::tests::max_pos_transformer::MAX_POSTransformer;
use crate::c::model_descriptor::ModelDescriptor;
use crate::b::transformer_model::TransformerModel;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_transformer_model_encode::tests::fixture_transformer_fn::fixtureTransformer;
use crate::a::device_kind::DeviceKind::Cpu;
use crate::a::transformer_error::TransformerError::Incompatible;
use std::result::Result::Err;

#[test]
fn too_large_max_seq_len_is_incompatible() {
    let mut fx = fixtureTransformer();
    fx.desc.max_seq_len = MAX_POSTransformer + 1;
    match TransformerModel::load(&fx.desc, Cpu) {
        Err(Incompatible { reason }) => {
            assert!(reason.contains("33") && reason.contains("32"), "{reason}");
        }
        other => panic!("unexpected: {:?}", other.err()),
    }
}
