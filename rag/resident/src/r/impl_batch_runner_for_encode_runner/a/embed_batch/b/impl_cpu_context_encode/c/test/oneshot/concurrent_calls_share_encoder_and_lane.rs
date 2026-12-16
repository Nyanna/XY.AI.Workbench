use crate::e::completion_event::CompletionEvent;
use crate::a::d_type_d::DTypeD;
use crate::c::encoder::Encoder;
use crate::a::encoder_error::EncoderError;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::oneshot::tests::hidden_encoder::HIDDENEncoder;
use crate::e::lane::Lane;
use crate::a::normalization::Normalization;
use crate::a::projection::Projection;
use crate::d::tensor_ref::TensorRef;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::oneshot::tests::test_dir_encoder::TestDirEncoder;
use crate::b::transformer_model::TransformerModel;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::oneshot::tests::batch_encoder::batchEncoder;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::oneshot::tests::lane_encoder::laneEncoder;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::oneshot::tests::load_model::load_model;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::oneshot::tests::read_all::read_all;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::oneshot::tests::sample_encoder::sampleEncoder;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::oneshot::tests::tensor_encoder::tensorEncoder;
use crate::a::pooling::Pooling::Mean;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::ops::Index;
use std::option::Option::None;
use std::sync::Arc;
use std::thread::spawn;
use std::vec::Vec;

#[test]
fn concurrent_calls_share_encoder_and_lane() {
    let (_d, model) = load_model();
    let enc = Arc::new(
        Encoder::new(model, None, Mean, Normalization::L2, DTypeD::F32).unwrap(),
    );
    let lane = Arc::new(laneEncoder());
    let handles: Vec<_> = (0..4)
        .map(|_| {
            let (enc, lane) = (enc.clone(), lane.clone());
            spawn(move || {
                let (ids, mask) = sampleEncoder(2, 4);
                let input = batchEncoder(&ids, &mask, 2, 4);
                let output = tensorEncoder(&[2, HIDDENEncoder], DTypeD::F32);
                let done = enc
                    .encode_async(&lane, &input, &output, 2, 4, vec![])
                    .unwrap();
                done.wait().unwrap();
                read_all(&output)
            })
        })
        .collect();
    let results: Vec<_> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    assert!(results.windows(2).all(| w | w[0] == w[1]));
    assert!(results[0].iter().any(| b | * b != 0));
}
