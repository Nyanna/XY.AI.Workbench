use crate::b::cpu_compute_error::CpuComputeError;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::dim_max::DIMMax;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::fixture_max::FixtureMax;
use crate::c::max_sim::max_sim;
use std::clone::Clone;
use std::iter::Iterator;
use std::ops::Index;
use std::ops::Range;
use std::vec::Vec;

impl FixtureMax {
    pub(crate) fn score_matrix(&self, range: Range<u32>, queries: &[&[f32]]) -> Vec<Vec<f32>> {
        queries
            .iter()
            .map(|q| {
                range
                    .clone()
                    .map(|i| {
                        crate::c::max_sim::max_sim(q, &self.slots[i as usize], DIMMax).unwrap()
                    })
                    .collect()
            })
            .collect()
    }
}
