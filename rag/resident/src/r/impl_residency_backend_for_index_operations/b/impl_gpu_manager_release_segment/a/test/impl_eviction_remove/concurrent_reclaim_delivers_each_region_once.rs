use crate::j::manifest_store::ManifestStore;
use crate::b::region_handle::RegionHandle;
use crate::c::segment_spec::SegmentSpec;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::publish_specs::publish_specs;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::spec_manifest::specManifest;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::store_manifest::storeManifest;
use std::clone::Clone;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::sync::Arc;
use std::thread::spawn;
use std::vec::Vec;

#[test]
fn concurrent_reclaim_delivers_each_region_once() {
    let s = Arc::new(storeManifest());
    let specs: Vec<SegmentSpec> = (0..50).map(|i| specManifest(i, i * 10, 10, 0)).collect();
    publish_specs(&s, specs);
    publish_specs(&s, Vec::new());
    assert_eq!(s.retired_count(), 50);
    let handles: Vec<_> = (0..4)
        .map(|_| {
            let s = Arc::clone(&s);
            spawn(move || s.reclaim())
        })
        .collect();
    let mut all: Vec<RegionHandle> = handles
        .into_iter()
        .flat_map(|h| h.join().unwrap())
        .collect();
    assert_eq!(all.len(), 50);
    all.sort();
    all.dedup();
    assert_eq!(all.len(), 50);
}
