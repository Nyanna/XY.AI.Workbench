use crate::a::access_error::AccessError;
use crate::c::materialize_error::MaterializeError;
use crate::c::materialize_error::MaterializeError::Access;
use std::convert::From;

impl From<AccessError> for MaterializeError {
    fn from(e: AccessError) -> Self {
        Access(e)
    }
}
