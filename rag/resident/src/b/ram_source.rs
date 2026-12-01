use crate::a::segment_id::SegmentId;
use std::clone::Clone;
use std::collections::HashMap;
use std::option::Option;
use std::vec::Vec;

#[derive(Debug, Clone)]
pub(crate) struct RamSource {
    pub(crate) dim: u32,
    pub(crate) segments: HashMap<SegmentId, Vec<Option<Vec<f32>>>>,
    pub(crate) offsets: HashMap<SegmentId, Vec<u64>>,
}
