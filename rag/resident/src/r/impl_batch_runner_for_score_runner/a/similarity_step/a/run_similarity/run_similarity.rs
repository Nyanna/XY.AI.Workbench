use crate::b::candidate_similarity::CandidateSimilarity;
use crate::e::candidate_source::CandidateSource;
use crate::a::entry_id::EntryId;
use crate::a::extensions::Extensions;
use crate::b::hit_result::HitResult;
use crate::a::index_id::IndexId;
use crate::a::precision::Precision;
use crate::d::scope::Scope;
use crate::a::scoring::Scoring;
use crate::b::similarity_error::SimilarityError;
use crate::c::similarity_output::SimilarityOutput;
use crate::e::similarity_params::SimilarityParams;
use crate::a::source_error_similarity::SourceErrorSimilarity;
use crate::c::rank_order_similarity::rank_orderSimilarity;
use crate::r::impl_batch_runner_for_score_runner::a::similarity_step::a::run_similarity::a::score::score;
use std::collections::HashSet;
use std::default::Default;
use std::iter::Iterator;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;
use crate::b::similarity_error::SimilarityError::EmptyQueryVector;
use crate::b::similarity_error::SimilarityError::Source;
pub(crate) fn run_similarity(
    source: &dyn CandidateSource,
    queries: &[Vec<f32>],
    params: &SimilarityParams,
) -> Result<SimilarityOutput, SimilarityError> {
    run_similarity_with(source, queries, params, |q, row| score(params.scoring, q, row))
}
pub(crate) fn run_similarity_with(
    source: &dyn CandidateSource,
    queries: &[Vec<f32>],
    params: &SimilarityParams,
    score_row: impl Fn(&[f32], &[f32]) -> f32,
) -> Result<SimilarityOutput, SimilarityError> {
    if queries.is_empty() {
        return Ok(SimilarityOutput::default());
    }
    if let Some(query) = queries.iter().position(|q| q.is_empty()) {
        return Err(EmptyQueryVector {
            query,
        });
    }
    let candidates = source
        .candidates(&params.index, &params.scope, params.precision, &params.extensions)
        .map_err(Source)?;
    let mut seen = HashSet::with_capacity(candidates.len());
    let unique: Vec<&CandidateSimilarity> = candidates
        .iter()
        .filter(|c| seen.insert(c.id))
        .collect();
    let per_query = queries
        .iter()
        .map(|q| {
            if params.top_k == 0 {
                return Vec::new();
            }
            let mut hits: Vec<HitResult> = unique
                .iter()
                .filter(|c| c.vector.len() == q.len())
                .map(|c| HitResult {
                    id: c.id,
                    score: score_row(q, &c.vector),
                    stale: c.stale,
                })
                .collect();
            hits.sort_by(rank_orderSimilarity);
            hits.truncate(params.top_k);
            hits
        })
        .collect();
    Ok(SimilarityOutput { per_query })
}
#[cfg(test)]
#[path = "test/run_similarity.rs"]
mod tests;
