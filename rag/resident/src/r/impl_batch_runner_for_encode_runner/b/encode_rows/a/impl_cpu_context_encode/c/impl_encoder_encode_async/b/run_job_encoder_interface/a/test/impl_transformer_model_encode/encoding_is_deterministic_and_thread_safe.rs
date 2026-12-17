use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_transformer_model_encode::tests::fixture_transformer::FixtureTransformer;
use crate::a::transformer_error::TransformerError;
use crate::b::transformer_model::TransformerModel;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_transformer_model_encode::tests::fixture_transformer_fn::fixtureTransformer;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_transformer_model_encode::tests::inputs_transformer::inputsTransformer;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_transformer_model_encode::tests::load_cpu::load_cpu;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_transformer_model_encode::tests::max_diff_transformer::max_diffTransformer;
use std::iter::Iterator;
use std::thread::scope as thread_scope;
use std::vec::Vec;

#[test]
fn encoding_is_deterministic_and_thread_safe() {
    let model = load_cpu(&fixtureTransformer());
    let (rows, seq) = (2, 7);
    let (ids, mask) = inputsTransformer(rows, seq);
    let baseline = model.encode(&ids, &mask, rows, seq).unwrap();
    assert_eq!(baseline, model.encode(& ids, & mask, rows, seq).unwrap());
    thread_scope(|scope| {
        let handles: Vec<_> = (0..4)
            .map(|_| scope.spawn(|| model.encode(&ids, &mask, rows, seq).unwrap()))
            .collect();
        for h in handles {
            assert!(max_diffTransformer(& h.join().unwrap(), & baseline) < 1e-6);
        }
    });
}
