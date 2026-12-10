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
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::read_all::read_all;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::sample_encoder::sampleEncoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::tensor_encoder::tensorEncoder;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::ops::Index;
use std::option::Option::None;
use std::sync::Arc;
use std::vec::Vec;

#[test]
fn concurrent_calls_share_encoder_and_lane() {
    let (_d, model) = load_model();
    let enc = Arc::new(
        Encoder::new(model, None, Pooling::Mean, Normalization::L2, DType::F32).unwrap(),
    );
    let lane = Arc::new(laneEncoder());
    let handles: Vec<_> = (0..4)
        .map(|_| {
            let (enc, lane) = (enc.clone(), lane.clone());
            std::thread::spawn(move || {
                let (ids, mask) = sampleEncoder(2, 4);
                let input = batchEncoder(&ids, &mask, 2, 4);
                let output = tensorEncoder(&[2, HIDDENEncoder], DType::F32);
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
