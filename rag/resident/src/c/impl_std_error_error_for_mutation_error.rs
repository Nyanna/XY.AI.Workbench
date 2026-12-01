use crate::a::access_error::AccessError;
use crate::b::mutation_error::MutationError;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;

impl std::error::Error for MutationError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            MutationError::Access(e) => Some(e),
            _ => None,
        }
    }
}
