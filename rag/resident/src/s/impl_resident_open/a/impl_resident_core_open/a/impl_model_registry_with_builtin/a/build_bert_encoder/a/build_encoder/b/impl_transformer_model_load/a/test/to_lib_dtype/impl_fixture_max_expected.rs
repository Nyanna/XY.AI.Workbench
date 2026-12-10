#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::fixture_max::FixtureMax;
use std::clone::Clone;
use std::cmp::Ord;
use std::cmp::PartialOrd;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::ops::Index;
use std::ops::Range;
use std::vec::Vec;

impl FixtureMax {
    pub(crate) fn expected(
        &self,
        range: Range<u32>,
        queries: &[&[f32]],
        k: usize,
    ) -> Vec<Vec<(u64, f32)>> {
        self.score_matrix(range.clone(), queries)
            .into_iter()
            .map(|row| {
                let mut hits: Vec<(u64, f32)> = row
                    .into_iter()
                    .zip(range.clone())
                    .map(|(s, i)| (self.offsets[i as usize], s))
                    .collect();
                hits.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap().then(a.0.cmp(&b.0)));
                hits.truncate(k);
                hits
            })
            .collect()
    }
}
