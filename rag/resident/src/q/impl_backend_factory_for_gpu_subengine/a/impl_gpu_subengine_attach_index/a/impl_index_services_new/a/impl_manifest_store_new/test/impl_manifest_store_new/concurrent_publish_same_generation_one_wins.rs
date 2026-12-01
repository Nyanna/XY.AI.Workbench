use crate::i::manifest::Manifest;
use crate::b::manifest_error::ManifestError;
use crate::j::manifest_store::ManifestStore;
use crate::c::segment_spec::SegmentSpec;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::spec_manifest::specManifest;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::store_manifest::storeManifest;
use std::clone::Clone;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::sync::Arc;
use std::thread;
use std::vec::Vec;

#[test]
fn concurrent_publish_same_generation_one_wins() {
    let s = Arc::new(storeManifest());
    let base = s.current();
    let candidates: Vec<Manifest> = (0..8)
        .map(|i| s.successor(&base, vec![specManifest(i, i * 10, 10, 0)]).unwrap())
        .collect();
    let handles: Vec<_> = candidates
        .into_iter()
        .map(|m| {
            let s = Arc::clone(&s);
            thread::spawn(move || s.publish(m).is_ok())
        })
        .collect();
    let wins = handles.into_iter().map(|h| h.join().unwrap()).filter(|ok| *ok).count();
    assert_eq!(wins, 1);
    assert_eq!(s.current().generation(), 1);
}
