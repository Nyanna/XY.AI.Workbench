use crate::f::run_similarity::a::candidate_similarity::CandidateSimilarity;
use crate::f::run_similarity::b::candidate_source::CandidateSource;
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
use crate::a::dot_cpu::dotCpu;
use crate::a::sq_dist_cpu::sq_distCpu;
use std::cmp::Ord;
use std::cmp::Ordering;
use std::cmp::PartialOrd;
use std::collections::HashSet;
use std::default::Default;
use std::iter::Iterator;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

pub(crate) fn run_similarity(
    source: &dyn CandidateSource,
    queries: &[Vec<f32>],
    params: &SimilarityParams,
) -> Result<SimilarityOutput, SimilarityError> {
    if queries.is_empty() {
        return Ok(SimilarityOutput::default());
    }
    if let Some(query) = queries.iter().position(|q| q.is_empty()) {
        return Err(SimilarityError::EmptyQueryVector {
            query,
        });
    }
    let candidates = source
        .candidates(&params.index, &params.scope, params.precision, &params.extensions)
        .map_err(SimilarityError::Source)?;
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
                    score: score(params.scoring, q, &c.vector),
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

pub(crate) fn rank_orderSimilarity(a: &HitResult, b: &HitResult) -> Ordering {
    match (a.score.is_nan(), b.score.is_nan()) {
        (true, true) => a.id.cmp(&b.id),
        (true, false) => Ordering::Greater,
        (false, true) => Ordering::Less,
        (false, false) => {
            b.score
                .partial_cmp(&a.score)
                .unwrap_or(Ordering::Equal)
                .then_with(|| a.id.cmp(&b.id))
        }
    }
}

pub(crate) fn score(scoring: Scoring, a: &[f32], b: &[f32]) -> f32 {
    match scoring {
        Scoring::DotProduct => dotCpu(a, b),
        Scoring::NegEuclidean => -sq_distCpu(a, b).sqrt(),
        _ => {
            let na = dotCpu(a, a).sqrt();
            let nb = dotCpu(b, b).sqrt();
            if na == 0.0 || nb == 0.0 { 0.0 } else { dotCpu(a, b) / (na * nb) }
        }
    }
}
