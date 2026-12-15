use crate::a::access_error::AccessError;
use crate::b::mutation_error::MutationError;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use crate::b::mutation_error::MutationError::Access;
use std::error::Error;

impl Error for MutationError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Access(e) => Some(e),
            _ => None,
        }
    }
}
