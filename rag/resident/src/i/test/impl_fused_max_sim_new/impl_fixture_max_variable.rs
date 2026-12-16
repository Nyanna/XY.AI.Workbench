use crate::i::impl_fused_max_sim_new::tests::fixture_max::FixtureMax;
use crate::b::region_handle::RegionHandle;
use crate::d::segment_desc::SegmentDesc;
use crate::c::segment_layout::SegmentLayout;
use crate::i::impl_fused_max_sim_new::tests::region_max::regionMax;

impl FixtureMax {
    pub(crate) fn variable(&self) -> SegmentDesc {
        SegmentDesc {
            base: 0,
            entries: self.slots.len() as u64,
            layout: SegmentLayout::Variable {
                offsets: regionMax(9, 64),
            },
        }
    }
}
