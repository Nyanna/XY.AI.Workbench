#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::vocab_transformer::VOCABTransformer;
use std::iter::Iterator;
use std::vec::Vec;

pub(crate) fn inputsTransformer(rows: usize, seq: usize) -> (Vec<u32>, Vec<u32>) {
    let ids = (0..rows * seq)
        .map(|i| ((i * 7 + (i / seq) * 3 + 1) % VOCABTransformer) as u32)
        .collect();
    (ids, vec![1; rows * seq])
}
