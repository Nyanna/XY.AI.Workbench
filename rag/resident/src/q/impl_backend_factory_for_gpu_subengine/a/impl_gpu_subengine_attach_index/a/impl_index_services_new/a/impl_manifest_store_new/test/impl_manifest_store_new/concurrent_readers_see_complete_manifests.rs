use crate::j::lease_manifest::LeaseManifest;
use crate::i::manifest::Manifest;
use crate::b::manifest_error::ManifestError;
use crate::j::manifest_store::ManifestStore;
use crate::c::segment_spec::SegmentSpec;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::spec_manifest::specManifest;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::store_manifest::storeManifest;
use std::clone::Clone;
use std::iter::Iterator;
use std::mem::drop;
use std::sync::Arc;
use std::thread;
use std::vec::Vec;

#[test]
fn concurrent_readers_see_complete_manifests() {
    let s = Arc::new(storeManifest());
    let writer = {
        let s = Arc::clone(&s);
        thread::spawn(move || {
            for i in 0..200u64 {
                let specs = (0..=i % 5).map(|k| specManifest(k, k * 10, 10, i)).collect();
                let next = s.successor(&s.current(), specs).unwrap();
                drop(s.publish(next));
            }
        })
    };
    let readers: Vec<_> = (0..4)
        .map(|_| {
            let s = Arc::clone(&s);
            thread::spawn(move || {
                for _ in 0..500 {
                    let l = s.lease();
                    let m = l.manifest();
                    assert_eq!(m.kernel_table().len(), 24 * m.len());
                    assert_eq!(l.generation(), m.generation());
                }
            })
        })
        .collect();
    writer.join().unwrap();
    for r in readers {
        r.join().unwrap();
    }
}
