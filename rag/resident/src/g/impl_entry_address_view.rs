use crate::f::entry_address::EntryAddress;
use crate::c::segment_view::SegmentView;

impl EntryAddress {
    fn view(&self) -> &SegmentView {
        &self.view
    }
}
