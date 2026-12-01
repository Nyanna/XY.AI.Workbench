use crate::e::batch_spec::BatchSpec;
use crate::b::region_handle::RegionHandle;
use crate::d::segment_desc::SegmentDesc;
use crate::c::segment_layout::SegmentLayout;
use std::option::Option::None;
use std::time::Duration;

pub(crate) fn specKernel(queries: u32) -> BatchSpec {
    BatchSpec {
        segments: vec![SegmentDesc {
            base: 0,
            entries: 4,
            layout: SegmentLayout::Fixed { stride: 16 },
        }],
        query_count: queries,
        params: None,
        time_budget: Duration::from_millis(7),
    }
}
