use crate::c::segment_view::SegmentView;
use crate::f::segment_writer::SegmentWriter;

impl SegmentWriter {
    pub(crate) fn view(&self) -> SegmentView {
        self.view
    }
}
