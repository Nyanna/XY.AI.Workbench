#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::vocab_encoder::VOCABEncoder;
use std::cmp::Ord;
use std::convert::From;
use std::vec::Vec;

pub(crate) fn sampleEncoder(rows: usize, seq: usize) -> (Vec<u32>, Vec<u32>) {
    let mut ids = Vec::new();
    let mut mask = Vec::new();
    for r in 0..rows {
        let valid = seq - r.min(seq - 1);
        for s in 0..seq {
            ids.push(((r * 7 + s * 3) % (VOCABEncoder - 1) + 1) as u32);
            mask.push(u32::from(s < valid));
        }
    }
    (ids, mask)
}
