use crate::e::completion_event::CompletionEvent;
use crate::a::d_type_d::DTypeD;
use crate::c::encoder::Encoder;
use crate::a::encoder_error::EncoderError;
use crate::d::event::Event;
use crate::b::event_error::EventError;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::oneshot::tests::hidden_encoder::HIDDENEncoder;
use crate::e::lane::Lane;
use crate::a::normalization::Normalization;
use crate::a::projection::Projection;
use crate::d::tensor_ref::TensorRef;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::oneshot::tests::test_dir_encoder::TestDirEncoder;
use crate::b::transformer_model::TransformerModel;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::oneshot::tests::vocab_encoder::VOCABEncoder;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::oneshot::tests::batch_encoder::batchEncoder;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::oneshot::tests::lane_encoder::laneEncoder;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::oneshot::tests::load_model::load_model;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::oneshot::tests::tensor_encoder::tensorEncoder;
use crate::a::pooling::Pooling::Mean;
use std::option::Option::None;
use std::result::Result::Ok;

#[test]
fn is_complete_does_not_consume_error() {
    let (_d, model) = load_model();
    let enc = Encoder::new(model, None, Mean, Normalization::L2, DTypeD::F32)
        .unwrap();
    let input = batchEncoder(&[VOCABEncoder as u32, 1], &[1, 1], 1, 2);
    let output = tensorEncoder(&[1, HIDDENEncoder], DTypeD::F32);
    let done = enc.encode_async(&laneEncoder(), &input, &output, 1, 2, vec![]).unwrap();
    done.event().wait().unwrap();
    assert_eq!(done.is_complete(), Ok(true));
    assert!(done.wait().is_err());
    assert_eq!(done.wait(), Ok(()));
}
