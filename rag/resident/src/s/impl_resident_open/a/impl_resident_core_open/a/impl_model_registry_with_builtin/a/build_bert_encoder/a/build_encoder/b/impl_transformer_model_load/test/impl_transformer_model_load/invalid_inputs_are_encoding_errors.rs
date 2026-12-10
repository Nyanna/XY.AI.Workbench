#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::fixture_transformer::FixtureTransformer;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::seq_transformer::SEQTransformer;
use crate::a::transformer_error::TransformerError;
use crate::b::transformer_model::TransformerModel;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::vocab_transformer::VOCABTransformer;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::fixture_transformer_fn::fixtureTransformer;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::inputs_transformer::inputsTransformer;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::load_cpu::load_cpu;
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
        matches!(r, Err(TransformerError::EncodingFailed { .. }))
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
        Err(TransformerError::EncodingFailed { reason }) => {
            assert!(reason.contains(& VOCABTransformer.to_string()), "{reason}");
        }
        other => panic!("unexpected: {other:?}"),
    }
    assert!(is_err(model.encode(& [], & [], usize::MAX, 2)));
    assert!(is_err(model.encode(& [], & [], 2, usize::MAX)));
}
