use crate::a::epoch::Epoch;
use crate::b::region_handle::RegionHandle;
use crate::c::segment::Segment;
use crate::c::segment_table::SegmentTable;
use crate::g::table_swap::TableSwap;
use crate::c::table_swap_error::TableSwapError;

pub(crate) fn publish_initial(swap: &TableSwap, segs: &[&Segment]) -> Epoch {
    let mut t = swap.next_table();
    for s in segs {
        t.add(s.region);
    }
    swap.publish(t).unwrap()
}
