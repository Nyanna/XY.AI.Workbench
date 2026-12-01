use crate::a::segment_id::SegmentId;
use crate::c::workload::Workload;

impl Workload {
    pub(crate) fn segment(&self) -> SegmentId {
        SegmentId(0)
    }
}
