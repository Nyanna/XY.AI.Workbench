use crate::a::device_handle::DeviceHandle;
use crate::e::lane::Lane;
use crate::b::lane_config::LaneConfig;
use crate::a::lane_kind::LaneKind;
use crate::i::manifest::Manifest;
use crate::j::manifest_store::ManifestStore;
use crate::c::segment_spec::SegmentSpec;
use crate::a::sync_error_manifest::SyncErrorManifest;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::next_of::next_of;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::store_manifest::storeManifest;
use std::option::Option::None;
use std::result::Result::Ok;
use std::vec::Vec;

#[test]
fn stage_copy_record_error_stages_nothing() {
    let s = storeManifest();
    let cfg = LaneConfig::preset(LaneKind::CopyH2D, DeviceHandle::Cpu);
    let mut lane = Lane::new(cfg, None);
    let err = s.stage_copy(&mut lane, |_| Ok(()), next_of(&s, Vec::new())).unwrap_err();
    assert!(! err.cause.is_empty());
    assert_eq!(s.staged_count(), 0);
}
