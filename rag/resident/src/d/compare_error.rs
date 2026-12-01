use crate::a::d_type::DType;
use crate::a::scorer_error::ScorerError;
use crate::c::top_k_error::TopKError;

#[derive(Debug)]
pub(crate) enum CompareError {
    Candidate(ScorerError),
    Reference(ScorerError),
    TopK(TopKError),
    UnsupportedDType(DType),
}
