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
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::oneshot::oneshot;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::oneshot::tests::read_all::read_all;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::oneshot::tests::sample_encoder::sampleEncoder;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::oneshot::tests::tensor_encoder::tensorEncoder;
use crate::a::pooling::Pooling::Mean;
use std::iter::Iterator;
use std::option::Option::None;
use std::result::Result::Ok;

#[test]
fn runs_on_calling_thread_and_is_complete_on_return() {
    let (_d, model) = load_model();
    let enc = Encoder::new(model, None, Mean, Normalization::L2, DTypeD::F32)
        .unwrap();
    let (ids, mask) = sampleEncoder(2, 3);
    let input = batchEncoder(&ids, &mask, 2, 3);
    let output = tensorEncoder(&[2, HIDDENEncoder], DTypeD::F32);
    let (tx, rx) = oneshot();
    let done = enc.encode_async(&laneEncoder(), &input, &output, 2, 3, vec![tx]).unwrap();
    assert_eq!(done.is_complete(), Ok(true));
    assert_eq!(rx.try_recv(), Ok(Ok(())));
    assert!(read_all(& output).iter().any(| b | * b != 0));
}
