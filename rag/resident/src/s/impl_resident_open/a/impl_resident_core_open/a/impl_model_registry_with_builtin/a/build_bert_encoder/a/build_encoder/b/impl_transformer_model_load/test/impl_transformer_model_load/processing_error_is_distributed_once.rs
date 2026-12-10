use crate::e::completion_event::CompletionEvent;
use crate::a::d_type::DType;
use crate::c::encoder::Encoder;
use crate::a::encoder_error::EncoderError;
use crate::d::event::Event;
use crate::b::event_error::EventError;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::hidden_encoder::HIDDENEncoder;
use crate::e::lane::Lane;
use crate::a::normalization::Normalization;
use crate::a::pooling::Pooling;
use crate::a::projection::Projection;
use crate::d::tensor_ref::TensorRef;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::test_dir_encoder::TestDirEncoder;
use crate::b::transformer_model::TransformerModel;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::vocab_encoder::VOCABEncoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::batch_encoder::batchEncoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::lane_encoder::laneEncoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::load_model::load_model;
use crate::r::impl_batch_runner_for_encode_runner::b::impl_cpu_context_encode::c::oneshot::oneshot;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::read_all::read_all;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::tensor_encoder::tensorEncoder;
use std::clone::Clone;
use std::iter::Iterator;
use std::mem::drop;
use std::option::Option::None;
use std::result::Result::Err;
use std::result::Result::Ok;

#[test]
fn processing_error_is_distributed_once() {
    let (_d, model) = load_model();
    let enc = Encoder::new(model, None, Pooling::Mean, Normalization::L2, DType::F32)
        .unwrap();
    let input = batchEncoder(&[VOCABEncoder as u32 + 3, 1], &[1, 1], 1, 2);
    let output = tensorEncoder(&[1, HIDDENEncoder], DType::F32);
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
