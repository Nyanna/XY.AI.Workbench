use crate::d::compare_error::CompareError;
use crate::a::d_type_d::DTypeD;
use crate::c::top_k_error::TopKError;
use std::fmt;

impl fmt::Display for CompareError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CompareError::Candidate(e) => write!(f, "candidate scorer failed: {e}"),
            CompareError::Reference(e) => write!(f, "reference scorer failed: {e}"),
            CompareError::TopK(e) => write!(f, "top-k reduction failed: {e}"),
            CompareError::UnsupportedDType(d) => {
                write!(f, "no comparison tolerance for {d:?}")
            }
        }
    }
}
