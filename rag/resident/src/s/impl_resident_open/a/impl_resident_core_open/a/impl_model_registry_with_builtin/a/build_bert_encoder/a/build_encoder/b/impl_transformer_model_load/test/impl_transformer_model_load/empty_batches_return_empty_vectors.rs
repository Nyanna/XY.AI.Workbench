#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::fixture_transformer::FixtureTransformer;
use crate::a::transformer_error::TransformerError;
use crate::b::transformer_model::TransformerModel;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::fixture_transformer_fn::fixtureTransformer;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::load_cpu::load_cpu;
use std::vec::Vec;

#[test]
fn empty_batches_return_empty_vectors() {
    let model = load_cpu(&fixtureTransformer());
    assert_eq!(model.encode(& [], & [], 0, 0).unwrap(), Vec::< f32 >::new());
    assert_eq!(model.encode(& [], & [], 0, 4).unwrap(), Vec::< f32 >::new());
    assert_eq!(model.encode(& [], & [], 3, 0).unwrap(), Vec::< f32 >::new());
}
