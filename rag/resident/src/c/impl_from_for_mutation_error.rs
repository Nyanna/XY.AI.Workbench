use crate::a::access_error::AccessError;
use crate::b::mutation_error::MutationError;
use std::convert::From;
use crate::b::mutation_error::MutationError::Access;

impl From<AccessError> for MutationError {
    fn from(e: AccessError) -> Self {
        Access(e)
    }
}
