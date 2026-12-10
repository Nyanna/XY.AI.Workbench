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
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::tensor_encoder::tensorEncoder;
use std::option::Option::None;
use std::result::Result::Ok;

#[test]
fn is_complete_does_not_consume_error() {
    let (_d, model) = load_model();
    let enc = Encoder::new(model, None, Pooling::Mean, Normalization::L2, DType::F32)
        .unwrap();
    let input = batchEncoder(&[VOCABEncoder as u32, 1], &[1, 1], 1, 2);
    let output = tensorEncoder(&[1, HIDDENEncoder], DType::F32);
    let done = enc.encode_async(&laneEncoder(), &input, &output, 1, 2, vec![]).unwrap();
    done.event().wait().unwrap();
    assert_eq!(done.is_complete(), Ok(true));
    assert!(done.wait().is_err());
    assert_eq!(done.wait(), Ok(()));
}
