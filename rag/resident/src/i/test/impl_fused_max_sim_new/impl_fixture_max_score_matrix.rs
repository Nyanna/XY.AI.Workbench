use crate::b::cpu_compute_error::CpuComputeError;
use crate::i::impl_fused_max_sim_new::tests::dim_max::DIMMax;
use crate::i::impl_fused_max_sim_new::tests::fixture_max::FixtureMax;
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
