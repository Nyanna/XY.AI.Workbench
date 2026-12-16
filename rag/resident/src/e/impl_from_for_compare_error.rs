use crate::d::compare_error::CompareError::TopK;
use crate::d::compare_error::CompareError;
use crate::c::top_k_error::TopKError;
use std::convert::From;

impl From<TopKError> for CompareError {
    fn from(e: TopKError) -> Self {
        TopK(e)
    }
}
