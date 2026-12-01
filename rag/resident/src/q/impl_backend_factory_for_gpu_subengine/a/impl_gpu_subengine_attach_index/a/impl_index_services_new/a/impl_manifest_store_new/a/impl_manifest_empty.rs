use crate::i::manifest::Manifest;
use crate::c::segment_spec::SegmentSpec;
use crate::g::segment_state::SegmentState;
use std::vec::Vec;

impl Manifest {
    pub(crate) fn empty() -> Manifest {
        Manifest::from_parts(0, Vec::new(), Vec::new())
    }
}
