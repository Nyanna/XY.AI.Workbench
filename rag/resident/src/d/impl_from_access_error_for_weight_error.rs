use crate::c::weight_error::WeightError::Access;
use crate::a::access_error::AccessError;
use crate::c::weight_error::WeightError;
use std::convert::From;

impl From<AccessError> for WeightError {
    fn from(e: AccessError) -> Self {
        Access(e)
    }
}
