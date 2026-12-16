use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_transformer_model_encode::tests::fixture_transformer::FixtureTransformer;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_transformer_model_encode::tests::seq_transformer::SEQTransformer;
use crate::a::transformer_error::TransformerError;
use crate::b::transformer_model::TransformerModel;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_transformer_model_encode::tests::vocab_transformer::VOCABTransformer;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_transformer_model_encode::tests::fixture_transformer_fn::fixtureTransformer;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_transformer_model_encode::tests::inputs_transformer::inputsTransformer;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_transformer_model_encode::tests::load_cpu::load_cpu;
use crate::a::transformer_error::TransformerError::EncodingFailed;
use std::clone::Clone;
use std::ops::Fn;
use std::ops::Index;
use std::ops::IndexMut;
use std::result::Result::Err;
use std::result::Result;
use std::string::ToString;
use std::vec::Vec;

#[test]
fn invalid_inputs_are_encoding_errors() {
    let model = load_cpu(&fixtureTransformer());
    let (ids, mask) = inputsTransformer(2, 4);
    let is_err = |r: Result<Vec<f32>, TransformerError>| {
        matches!(r, Err(EncodingFailed { .. }))
    };
    assert!(is_err(model.encode(& ids[1..], & mask, 2, 4)));
    assert!(is_err(model.encode(& ids, & mask[1..], 2, 4)));
    assert!(is_err(model.encode(& ids, & mask, 2, 5)));
    assert!(is_err(model.encode(& ids, & mask, 3, 4)));
    let long_ids = vec![1u32; SEQTransformer + 1];
    assert!(is_err(model.encode(& long_ids, & long_ids, 1, SEQTransformer + 1)));
    let mut bad = ids.clone();
    bad[3] = VOCABTransformer as u32;
    match model.encode(&bad, &mask, 2, 4) {
        Err(EncodingFailed { reason }) => {
            assert!(reason.contains(& VOCABTransformer.to_string()), "{reason}");
        }
        other => panic!("unexpected: {other:?}"),
    }
    assert!(is_err(model.encode(& [], & [], usize::MAX, 2)));
    assert!(is_err(model.encode(& [], & [], 2, usize::MAX)));
}
