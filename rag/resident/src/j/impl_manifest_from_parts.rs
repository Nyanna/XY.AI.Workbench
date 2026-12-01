use crate::i::manifest::Manifest;
use crate::a::manifest_generation::ManifestGeneration;
use crate::h::manifest_inner::ManifestInner;
use crate::c::segment_spec::SegmentSpec;
use crate::g::segment_state::SegmentState;
use std::iter::Iterator;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::vec::Vec;

impl Manifest {
    pub(crate) fn from_parts(
        generation: ManifestGeneration,
        specs: Vec<SegmentSpec>,
        states: Vec<Arc<SegmentState>>,
    ) -> Manifest {
        let total_bytes = specs
            .iter()
            .fold(0u64, |acc, s| acc.saturating_add(s.bytes()));
        Manifest {
            inner: Arc::new(ManifestInner {
                generation,
                specs,
                states,
                total_bytes,
                leases: AtomicUsize::new(0),
            }),
        }
    }
}
