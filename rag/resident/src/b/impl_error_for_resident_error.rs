use crate::a::resident_error::ResidentError;
use crate::a::resident_error::ResidentError::Io;
use std::error::Error;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;

impl Error for ResidentError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Io { source, .. } => Some(source),
            _ => None,
        }
    }
}
