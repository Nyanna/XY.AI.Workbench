use crate::a::d_type_d::DTypeD;
use crate::a::scorer_error::ScorerError;
use crate::c::top_k_error::TopKError;

#[derive(Debug)]
pub(crate) enum CompareError {
    Candidate(ScorerError),
    Reference(ScorerError),
    TopK(TopKError),
    UnsupportedDType(DTypeD),
}
