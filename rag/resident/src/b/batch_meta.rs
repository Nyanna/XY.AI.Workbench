use crate::a::batch_key::BatchKey;
use std::option::Option;

/// Implemented by the queue metadata (readable without claiming).
pub(crate) trait BatchMeta {
    /// `None`: never joins a batch.
    fn batch_key(&self) -> Option<BatchKey>;
    /// Untruncated length per row; must equal the payload's `sequences()`.
    fn seq_lengths(&self) -> &[usize];
}
