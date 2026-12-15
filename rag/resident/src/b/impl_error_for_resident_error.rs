use crate::a::resident_error::ResidentError;
use std::error::Error;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use crate::a::resident_error::ResidentError::Io;

impl Error for ResidentError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Io { source, .. } => Some(source),
            _ => None,
        }
    }
}
