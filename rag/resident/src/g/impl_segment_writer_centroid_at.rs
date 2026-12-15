use crate::a::centroid_id::CentroidId;
use crate::a::no_centroid::NO_CENTROID;
use crate::f::segment_writer::SegmentWriter;
use std::ops::Index;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::Relaxed;

impl SegmentWriter {
    pub(crate) fn centroid_at(&self, idx: usize) -> Option<CentroidId> {
        match self.centroids[idx].load(Relaxed) {
            NO_CENTROID => None,
            v => Some(CentroidId(v)),
        }
    }
}
