use crate::f::segment_binding::SegmentBinding;
use crate::a::segment_id::SegmentId;
use std::marker::Send;
use std::marker::Sync;
use std::option::Option;

/// Implemented by the manager; must not block.
pub(crate) trait SegmentDirectory: Send + Sync {
    /// `None` if nothing is known for the id.
    fn binding(&self, id: SegmentId) -> Option<SegmentBinding>;
}
