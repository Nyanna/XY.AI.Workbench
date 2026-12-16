use crate::d::compare_error::CompareError;
use crate::a::d_type_d::DTypeD;
use crate::c::top_k_error::TopKError;
use crate::d::compare_error::CompareError::Candidate;
use crate::d::compare_error::CompareError::Reference;
use crate::d::compare_error::CompareError::TopK;
use crate::d::compare_error::CompareError::UnsupportedDType;
use std::convert::AsRef;
use std::error::Error;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;

impl Error for CompareError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Candidate(e) | Reference(e) => Some(e.as_ref()),
            TopK(e) => Some(e),
            UnsupportedDType(_) => None,
        }
    }
}
