#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::fixture_transformer::FixtureTransformer;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::hidden_transformer::HIDDENTransformer;
use crate::a::transformer_error::TransformerError;
use crate::b::transformer_model::TransformerModel;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::fixture_transformer_fn::fixtureTransformer;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::inputs_transformer::inputsTransformer;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::load_cpu::load_cpu;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::max_diff_transformer::max_diffTransformer;
use std::iter::Iterator;
use std::ops::Index;

#[test]
fn output_length_and_layout() {
    let model = load_cpu(&fixtureTransformer());
    let (rows, seq) = (3, 5);
    let (ids, mask) = inputsTransformer(rows, seq);
    let out = model.encode(&ids, &mask, rows, seq).unwrap();
    assert_eq!(out.len(), rows * seq * HIDDENTransformer);
    assert!(out.iter().all(| v | v.is_finite()));
    assert!(max_diffTransformer(& out[..HIDDENTransformer], & out[HIDDENTransformer..2 * HIDDENTransformer]) > 1e-4);
    for r in 0..rows {
        let single = model
            .encode(&ids[r * seq..(r + 1) * seq], &mask[r * seq..(r + 1) * seq], 1, seq)
            .unwrap();
        let chunk = &out[r * seq * HIDDENTransformer..(r + 1) * seq * HIDDENTransformer];
        assert!(max_diffTransformer(chunk, & single) < 1e-5, "row {r}");
    }
}
