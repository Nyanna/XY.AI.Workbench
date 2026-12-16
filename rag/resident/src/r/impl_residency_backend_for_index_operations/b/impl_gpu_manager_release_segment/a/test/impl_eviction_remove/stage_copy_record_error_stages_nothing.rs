use crate::e::lane::Lane;
use crate::b::lane_config::LaneConfig;
use crate::i::manifest::Manifest;
use crate::j::manifest_store::ManifestStore;
use crate::c::segment_spec::SegmentSpec;
use crate::a::sync_error_manifest::SyncErrorManifest;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::next_of::next_of;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::store_manifest::storeManifest;
use crate::a::device_handle::DeviceHandle::Cpu;
use crate::a::lane_kind::LaneKind::CopyH2D;
use std::option::Option::None;
use std::result::Result::Ok;
use std::vec::Vec;

#[test]
fn stage_copy_record_error_stages_nothing() {
    let s = storeManifest();
    let cfg = LaneConfig::preset(CopyH2D, Cpu);
    let mut lane = Lane::new(cfg, None);
    let err = s.stage_copy(&mut lane, |_| Ok(()), next_of(&s, Vec::new())).unwrap_err();
    assert!(! err.cause.is_empty());
    assert_eq!(s.staged_count(), 0);
}
