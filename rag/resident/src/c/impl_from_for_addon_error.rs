use crate::b::addon_error::AddonError::Enqueue;
use crate::b::addon_error::AddonError;
use crate::a::enqueue_error::EnqueueError;
use std::convert::From;

impl From<EnqueueError> for AddonError {
    fn from(e: EnqueueError) -> Self {
        Enqueue(e)
    }
}
