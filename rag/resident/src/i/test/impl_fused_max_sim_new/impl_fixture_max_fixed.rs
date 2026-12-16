use crate::i::impl_fused_max_sim_new::tests::fixture_max::FixtureMax;
use crate::d::segment_desc::SegmentDesc;
use crate::c::segment_layout::SegmentLayout;

impl FixtureMax {
    pub(crate) fn fixed(&self, stride: u64) -> SegmentDesc {
        SegmentDesc {
            base: 0,
            entries: self.slots.len() as u64,
            layout: SegmentLayout::Fixed { stride },
        }
    }
}
