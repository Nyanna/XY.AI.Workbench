use crate::b::candidate_similarity::CandidateSimilarity;
use std::vec::Vec;

pub(crate) struct FixedSimilarity(pub(crate) Vec<CandidateSimilarity>);
