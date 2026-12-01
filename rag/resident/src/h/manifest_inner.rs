use crate::a::manifest_generation::ManifestGeneration;
use crate::c::segment_spec::SegmentSpec;
use crate::g::segment_state::SegmentState;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::vec::Vec;

pub(crate) struct ManifestInner {
    pub(crate) generation: ManifestGeneration,
    pub(crate) specs: Vec<SegmentSpec>,
    pub(crate) states: Vec<Arc<SegmentState>>,
    pub(crate) total_bytes: u64,
    pub(crate) leases: AtomicUsize,
}
