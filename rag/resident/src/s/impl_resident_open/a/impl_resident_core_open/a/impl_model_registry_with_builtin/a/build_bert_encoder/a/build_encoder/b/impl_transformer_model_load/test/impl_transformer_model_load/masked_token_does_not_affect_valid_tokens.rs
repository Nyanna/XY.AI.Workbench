#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::fixture_transformer::FixtureTransformer;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::hidden_transformer::HIDDENTransformer;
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
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::max_diff_transformer::max_diffTransformer;
use std::clone::Clone;
use std::iter::Iterator;
use std::ops::Index;
use std::ops::IndexMut;

#[test]
fn masked_token_does_not_affect_valid_tokens() {
    let model = load_cpu(&fixtureTransformer());
    let (rows, seq) = (2, 6);
    let (ids, mut mask) = inputsTransformer(rows, seq);
    mask[4] = 0;
    mask[5] = 0;
    let base = model.encode(&ids, &mask, rows, seq).unwrap();
    let mut changed = ids.clone();
    changed[4] = (ids[4] + 11) % VOCABTransformer as u32;
    changed[5] = (ids[5] + 5) % VOCABTransformer as u32;
    let other = model.encode(&changed, &mask, rows, seq).unwrap();
    assert!(max_diffTransformer(& base[..4 * HIDDENTransformer], & other[..4 * HIDDENTransformer]) < 1e-5);
    assert!(max_diffTransformer(& base[seq * HIDDENTransformer..], & other[seq * HIDDENTransformer..]) < 1e-6);
    assert!(base.iter().all(| v | v.is_finite()));
    assert!(other.iter().all(| v | v.is_finite()));
}
