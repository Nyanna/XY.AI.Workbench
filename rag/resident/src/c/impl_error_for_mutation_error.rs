use crate::a::access_error::AccessError;
use crate::b::mutation_error::MutationError;
use crate::b::mutation_error::MutationError::Access;
use std::error::Error;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;

impl Error for MutationError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Access(e) => Some(e),
            _ => None,
        }
    }
}
