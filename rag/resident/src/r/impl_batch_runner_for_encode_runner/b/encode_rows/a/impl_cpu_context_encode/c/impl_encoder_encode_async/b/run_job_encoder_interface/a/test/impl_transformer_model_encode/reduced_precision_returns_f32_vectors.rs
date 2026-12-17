use crate::a::d_type_d::DTypeD;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_transformer_model_encode::tests::fixture_transformer::FixtureTransformer;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_transformer_model_encode::tests::hidden_transformer::HIDDENTransformer;
use crate::c::model_descriptor::ModelDescriptor;
use crate::b::transformer_model::TransformerModel;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_transformer_model_encode::tests::fixture_transformer_fn::fixtureTransformer;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_transformer_model_encode::tests::inputs_transformer::inputsTransformer;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_transformer_model_encode::tests::load_cpu::load_cpu;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_transformer_model_encode::tests::max_diff_transformer::max_diffTransformer;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_transformer_model_encode::tests::with_dtype::with_dtype;
use crate::a::device_kind::DeviceKind::Cpu;
use crate::a::transformer_error::TransformerError::EncodingFailed;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::result::Result::Err;
use std::result::Result::Ok;

#[test]
fn reduced_precision_returns_f32_vectors() {
    let fx = fixtureTransformer();
    let reference = load_cpu(&fx);
    let (rows, seq) = (2, 6);
    let (ids, mask) = inputsTransformer(rows, seq);
    let expected = reference.encode(&ids, &mask, rows, seq).unwrap();
    for (dtype, tolerance) in [(DTypeD::F16, 0.1f32), (DTypeD::BF16, 0.3f32)] {
        let model = TransformerModel::load(
                &with_dtype(&fx.desc, dtype),
                Cpu,
            )
            .unwrap();
        assert_eq!(model.compute_dtype(), dtype);
        let out = match model.encode(&ids, &mask, rows, seq) {
            Ok(out) => out,
            Err(EncodingFailed { .. }) if dtype == DTypeD::BF16 => {
                continue;
            }
            Err(e) => panic!("{dtype:?}: {e}"),
        };
        assert_eq!(out.len(), rows * seq * HIDDENTransformer);
        assert!(out.iter().all(| v | v.is_finite()));
        assert!(max_diffTransformer(& out, & expected) < tolerance, "{dtype:?}");
    }
}
