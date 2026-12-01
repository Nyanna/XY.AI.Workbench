use crate::b::advice_target::AdviceTarget;
use crate::b::arena_bytes::ArenaBytes;
use crate::d::index::Index;
use crate::b::index_error::IndexError;
use crate::b::byte_range::ByteRange as IndexByteRange;
use std::marker::Send;
use std::marker::Sync;
use std::option::Option;
use std::result::Result;
use std::sync::Arc;

/// Source of segment ranges (the index arena).
pub(crate) trait IndexArenaSource: Send + Sync {
    fn index(&self) -> &dyn Index;
    /// Exactly the bytes of this range. May touch pages, but does not block for I/O before the
    /// bytes are read.
    fn range_bytes(&self, range: &IndexByteRange) -> Result<ArenaBytes<'_>, IndexError>;
    /// Target for page-cache hints; `None` means no hints.
    fn advice_target(&self) -> Option<Arc<dyn AdviceTarget>>;
}
