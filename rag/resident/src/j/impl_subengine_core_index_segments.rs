use crate::a::index_id::IndexId;
use crate::c::index_segment::IndexSegment;
use crate::g::state_subengine::StateSubengine;
use crate::i::subengine_core::SubengineCore;
use crate::a::lock::lock;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::vec::Vec;

impl SubengineCore {
    pub(crate) fn index_segments(&self, index: &IndexId) -> Vec<IndexSegment> {
        lock(&self.state)
            .segments
            .iter()
            .filter(|s| s.index == *index)
            .cloned()
            .collect()
    }
}
