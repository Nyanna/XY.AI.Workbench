use crate::i::manifest::Manifest;
use crate::b::manifest_error::ManifestError;
use crate::j::manifest_store::ManifestStore;
use crate::c::segment_spec::SegmentSpec;
use std::vec::Vec;

pub(crate) fn next_of(store: &ManifestStore, specs: Vec<SegmentSpec>) -> Manifest {
    store.successor(&store.current(), specs).unwrap()
}
