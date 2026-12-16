use crate::b::addon_error::AddonError;
use crate::a::enqueue_error::EnqueueError;
use crate::b::addon_error::AddonError::Enqueue;
use std::error::Error;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;

impl Error for AddonError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Enqueue(e) => Some(e),
            _ => None,
        }
    }
}
