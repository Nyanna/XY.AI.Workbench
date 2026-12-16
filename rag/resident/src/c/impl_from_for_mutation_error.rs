use crate::b::mutation_error::MutationError::Access;
use crate::a::access_error::AccessError;
use crate::b::mutation_error::MutationError;
use std::convert::From;

impl From<AccessError> for MutationError {
    fn from(e: AccessError) -> Self {
        Access(e)
    }
}
