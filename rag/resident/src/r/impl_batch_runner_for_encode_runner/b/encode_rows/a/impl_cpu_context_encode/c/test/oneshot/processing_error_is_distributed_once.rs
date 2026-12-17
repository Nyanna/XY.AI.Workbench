use crate::e::completion_event::CompletionEvent;
use crate::a::d_type_d::DTypeD;
use crate::c::encoder::Encoder;
use crate::a::encoder_error::EncoderError;
use crate::d::event::Event;
use crate::b::event_error::EventError;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::oneshot::tests::hidden_encoder::HIDDENEncoder;
use crate::e::lane::Lane;
use crate::a::normalization::Normalization;
use crate::a::projection::Projection;
use crate::d::tensor_ref::TensorRef;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::oneshot::tests::test_dir_encoder::TestDirEncoder;
use crate::b::transformer_model::TransformerModel;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::oneshot::tests::vocab_encoder::VOCABEncoder;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::oneshot::tests::batch_encoder::batchEncoder;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::oneshot::tests::lane_encoder::laneEncoder;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::oneshot::tests::load_model::load_model;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::oneshot::oneshot;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::oneshot::tests::read_all::read_all;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::oneshot::tests::tensor_encoder::tensorEncoder;
use crate::a::pooling::Pooling::Mean;
use std::clone::Clone;
use std::iter::Iterator;
use std::mem::drop;
use std::option::Option::None;
use std::result::Result::Err;
use std::result::Result::Ok;

#[test]
fn processing_error_is_distributed_once() {
    let (_d, model) = load_model();
    let enc = Encoder::new(model, None, Mean, Normalization::L2, DTypeD::F32)
        .unwrap();
    let input = batchEncoder(&[VOCABEncoder as u32 + 3, 1], &[1, 1], 1, 2);
    let output = tensorEncoder(&[1, HIDDENEncoder], DTypeD::F32);
    let (tx, rx) = oneshot();
    let (tx_dropped, rx_dropped) = oneshot();
    drop(rx_dropped);
    let done = enc
        .encode_async(&laneEncoder(), &input, &output, 1, 2, vec![tx_dropped, tx])
        .unwrap();
    let clone = done.clone();
    let first = done.wait();
    assert!(matches!(first, Err(EncoderError::Processing(_))), "{first:?}");
    assert_eq!(clone.wait(), Ok(()));
    assert_eq!(done.wait(), Ok(()));
    assert_eq!(done.is_complete(), Ok(true));
    assert!(done.event().wait().is_ok());
    assert!(matches!(rx.try_recv(), Ok(Err(EncoderError::Processing(_)))));
    assert!(read_all(& output).iter().all(| b | * b == 0));
}
