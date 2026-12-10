#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::dim_max::DIMMax;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::val::val;
use std::iter::Iterator;
use std::vec::Vec;

pub(crate) fn queries() -> (Vec<f32>, Vec<f32>, Vec<f32>) {
    let q0: Vec<f32> = (0..2 * DIMMax).map(|i| val(i + 101)).collect();
    let q1: Vec<f32> = (0..DIMMax).map(|i| val(i + 202)).collect();
    (q0, q1, Vec::new())
}
