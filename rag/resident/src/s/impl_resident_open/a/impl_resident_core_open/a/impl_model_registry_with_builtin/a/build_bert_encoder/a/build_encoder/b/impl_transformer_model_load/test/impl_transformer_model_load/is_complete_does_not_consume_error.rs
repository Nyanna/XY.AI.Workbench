use crate::e::completion_event::CompletionEvent;
use crate::a::d_type::DTypeD;
use crate::c::encoder::Encoder;
use crate::a::encoder_error::EncoderError;
use crate::d::event::Event;
use crate::b::event_error::EventError;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::hidden_encoder::HIDDENEncoder;
use crate::e::lane::Lane;
use crate::a::normalization::Normalization;
use crate::a::pooling::Pooling;
use crate::a::projection::Projection;
use crate::d::tensor_ref::TensorRef;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::test_dir_encoder::TestDirEncoder;
use crate::b::transformer_model::TransformerModel;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::vocab_encoder::VOCABEncoder;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::batch_encoder::batchEncoder;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::lane_encoder::laneEncoder;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::load_model::load_model;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::tensor_encoder::tensorEncoder;
use std::option::Option::None;
use std::result::Result::Ok;
use crate::a::pooling::Pooling::Mean;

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
