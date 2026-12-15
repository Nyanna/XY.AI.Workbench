use crate::a::access_error::AccessError;
use crate::c::materialize_error::MaterializeError;
use std::convert::From;
use crate::c::materialize_error::MaterializeError::Access;

impl From<AccessError> for MaterializeError {
    fn from(e: AccessError) -> Self {
        Access(e)
    }
}
