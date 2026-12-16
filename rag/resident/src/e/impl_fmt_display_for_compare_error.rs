use crate::d::compare_error::CompareError::Candidate;
use crate::d::compare_error::CompareError::Reference;
use crate::d::compare_error::CompareError::TopK;
use crate::d::compare_error::CompareError::UnsupportedDType;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::d::compare_error::CompareError;
use crate::a::d_type_d::DTypeD;
use crate::c::top_k_error::TopKError;
use std::fmt;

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
