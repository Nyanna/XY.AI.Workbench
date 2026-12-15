use crate::d::compare_error::CompareError;
use crate::a::d_type::DTypeD;
use crate::c::top_k_error::TopKError;
use std::fmt;
use crate::d::compare_error::CompareError::Candidate;
use crate::d::compare_error::CompareError::Reference;
use crate::d::compare_error::CompareError::TopK;
use crate::d::compare_error::CompareError::UnsupportedDType;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

impl Display for CompareError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Candidate(e) => write!(f, "candidate scorer failed: {e}"),
            Reference(e) => write!(f, "reference scorer failed: {e}"),
            TopK(e) => write!(f, "top-k reduction failed: {e}"),
            UnsupportedDType(d) => {
                write!(f, "no comparison tolerance for {d:?}")
            }
        }
    }
}
