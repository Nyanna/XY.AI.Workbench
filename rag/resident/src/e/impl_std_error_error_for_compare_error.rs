use crate::d::compare_error::CompareError;
use crate::a::d_type_d::DTypeD;
use crate::c::top_k_error::TopKError;
use std::convert::AsRef;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;

impl std::error::Error for CompareError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            CompareError::Candidate(e) | CompareError::Reference(e) => Some(e.as_ref()),
            CompareError::TopK(e) => Some(e),
            CompareError::UnsupportedDType(_) => None,
        }
    }
}
