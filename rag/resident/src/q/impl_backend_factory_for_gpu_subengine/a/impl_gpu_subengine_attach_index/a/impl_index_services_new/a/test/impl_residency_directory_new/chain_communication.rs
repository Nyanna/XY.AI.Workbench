use crate::i::manifest::Manifest;
use crate::b::manifest_error::ManifestError;
use crate::j::manifest_store::ManifestStore;
use crate::c::segment_spec::SegmentSpec;
use crate::a::store_config::StoreConfig;
use std::default::Default;
use std::option::Option::None;
use std::option::Option::Some;
use std::vec::Vec;

pub(crate) fn chainCommunication(specs: Vec<Vec<SegmentSpec>>) -> Vec<Manifest> {
    let store = ManifestStore::new(StoreConfig::default());
    let mut out: Vec<Manifest> = Vec::new();
    for next_specs in specs {
        let next = match out.last() {
            Some(base) => store.successor(base, next_specs),
            None => store.successor(&store.current(), next_specs),
        }
            .unwrap();
        out.push(next);
    }
    out
}
