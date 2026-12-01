use crate::d::event::Event;
use crate::j::manifest_store::ManifestStore;
use crate::b::region_handle::RegionHandle;
use crate::e::retired_manifest::RetiredManifest;
use crate::f::is_done::is_done;
use crate::a::lock::lock;
use std::iter::Iterator;
use std::ops::DerefMut;
use std::vec::Vec;

impl ManifestStore {
    pub(crate) fn reclaim(&self) -> Vec<RegionHandle> {
        let mut queue = lock(&self.retire);
        let mut out = Vec::new();
        let mut kept = Vec::with_capacity(queue.len());
        for entry in queue.drain(..) {
            if entry.markers.iter().all(is_done) {
                out.push(entry.region);
            } else {
                kept.push(entry);
            }
        }
        *queue = kept;
        out
    }
}
