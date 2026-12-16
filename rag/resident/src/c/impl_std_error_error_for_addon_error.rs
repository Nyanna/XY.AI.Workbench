use crate::b::addon_error::AddonError;
use crate::a::enqueue_error::EnqueueError;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;

impl std::error::Error for AddonError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            AddonError::Enqueue(e) => Some(e),
            _ => None,
        }
    }
}
