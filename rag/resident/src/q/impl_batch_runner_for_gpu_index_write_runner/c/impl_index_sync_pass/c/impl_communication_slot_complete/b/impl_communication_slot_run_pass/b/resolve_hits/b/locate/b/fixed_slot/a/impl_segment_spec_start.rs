use crate::a::addr::Addr;
use crate::c::segment_spec::SegmentSpec;

impl SegmentSpec {
    pub(crate) fn start(&self) -> Addr {
        self.start
    }
}
