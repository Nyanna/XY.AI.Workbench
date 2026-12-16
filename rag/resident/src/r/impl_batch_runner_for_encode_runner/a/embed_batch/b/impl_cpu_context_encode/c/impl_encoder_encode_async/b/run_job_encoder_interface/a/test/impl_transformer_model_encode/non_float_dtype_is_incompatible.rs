use crate::a::d_type_d::DTypeD;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_transformer_model_encode::tests::fixture_transformer::FixtureTransformer;
use crate::c::model_descriptor::ModelDescriptor;
use crate::b::transformer_model::TransformerModel;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_transformer_model_encode::tests::fixture_transformer_fn::fixtureTransformer;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_transformer_model_encode::tests::with_dtype::with_dtype;
use crate::a::device_kind::DeviceKind::Cpu;
use crate::a::transformer_error::TransformerError::Incompatible;
use std::result::Result::Err;

#[test]
fn non_float_dtype_is_incompatible() {
    let fx = fixtureTransformer();
    for dtype in [DTypeD::U8, DTypeD::U32, DTypeD::I64] {
        let desc = with_dtype(&fx.desc, dtype);
        match TransformerModel::load(&desc, Cpu) {
            Err(Incompatible { reason }) => {
                assert!(reason.contains(& format!("{dtype:?}")), "{reason}");
            }
            other => panic!("unexpected: {:?}", other.err()),
        }
    }
}
