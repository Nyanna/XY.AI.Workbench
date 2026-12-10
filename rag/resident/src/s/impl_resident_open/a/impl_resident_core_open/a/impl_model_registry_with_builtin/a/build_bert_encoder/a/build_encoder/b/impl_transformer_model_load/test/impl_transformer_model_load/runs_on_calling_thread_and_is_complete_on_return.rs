use crate::e::completion_event::CompletionEvent;
use crate::a::d_type::DType;
use crate::c::encoder::Encoder;
use crate::a::encoder_error::EncoderError;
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
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::batch_encoder::batchEncoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::lane_encoder::laneEncoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::load_model::load_model;
use crate::r::impl_batch_runner_for_encode_runner::b::impl_cpu_context_encode::c::oneshot::oneshot;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::read_all::read_all;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::sample_encoder::sampleEncoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::tensor_encoder::tensorEncoder;
use std::iter::Iterator;
use std::option::Option::None;
use std::result::Result::Ok;

#[test]
fn runs_on_calling_thread_and_is_complete_on_return() {
    let (_d, model) = load_model();
    let enc = Encoder::new(model, None, Pooling::Mean, Normalization::L2, DType::F32)
        .unwrap();
    let (ids, mask) = sampleEncoder(2, 3);
    let input = batchEncoder(&ids, &mask, 2, 3);
    let output = tensorEncoder(&[2, HIDDENEncoder], DType::F32);
    let (tx, rx) = oneshot();
    let done = enc.encode_async(&laneEncoder(), &input, &output, 2, 3, vec![tx]).unwrap();
    assert_eq!(done.is_complete(), Ok(true));
    assert_eq!(rx.try_recv(), Ok(Ok(())));
    assert!(read_all(& output).iter().any(| b | * b != 0));
}
