use crate::a::batch_key::BatchKey;
use std::marker::Send;
use std::option::Option;
use std::vec::Vec;

/// Implemented by the payload (the claimed work).
pub(crate) trait BatchPayload: Send + 'static {
    /// `None`: not batchable, runs alone.
    fn batch_key(&self) -> Option<BatchKey>;
    /// Token sequences (rows) of this task; empty for non-token operations.
    fn sequences(&self) -> &[Vec<u32>];
}
