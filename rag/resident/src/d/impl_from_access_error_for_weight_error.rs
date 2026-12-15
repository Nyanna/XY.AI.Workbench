use crate::a::access_error::AccessError;
use crate::c::weight_error::WeightError;
use std::convert::From;
use crate::c::weight_error::WeightError::Access;

impl From<AccessError> for WeightError {
    fn from(e: AccessError) -> Self {
        Access(e)
    }
}
