use crate::e::candidate_source::CandidateSource;
use crate::a::scoring::Scoring;
use crate::b::similarity_error::SimilarityError;
use crate::c::similarity_output::SimilarityOutput;
use crate::e::similarity_params::SimilarityParams;
use crate::o::similarity_step_with::a::run_similarity_with::run_similarity_with;
use crate::o::similarity_step_with::b::run_similarity::a::score::score;
use std::result::Result;
use std::vec::Vec;

pub(crate) fn run_similarity(
    source: &dyn CandidateSource,
    queries: &[Vec<f32>],
    params: &SimilarityParams,
) -> Result<SimilarityOutput, SimilarityError> {
    run_similarity_with(source, queries, params, |q, row| score(params.scoring, q, row))
}

#[cfg(test)]
#[path = "test/run_similarity.rs"]
mod tests;
