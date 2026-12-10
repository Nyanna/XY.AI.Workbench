use crate::f::ensure_report::EnsureReport;
use crate::a::entry_id::EntryId;
use crate::e::gpu_config::GpuConfig;
use crate::f::gpu_error::GpuError;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::p::gpu_subengine::GpuSubengine;
use crate::a::index_id::IndexId;
use crate::f::index_manager::IndexManager;
use crate::o::index_memory::IndexMemory;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::index_rig_index::IndexRigIndex;
use crate::b::index_spec::IndexSpec;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::mock_backend_fixture::MockBackendFixture;
use crate::f::subengine::Subengine;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::config_fixture::configFixture;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::entries_subengine::entriesSubengine;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::index_rig_with::index_rig_with;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::index_spec_subengine::index_specSubengine;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::put_subengine::putSubengine;
use std::clone::Clone;
use std::sync::Arc;
use std::sync::atomic::Ordering;

#[test]
fn entries_are_loaded_in_batches_in_first_occurrence_order() {
    let mut cfg = configFixture();
    cfg.upload_batch = 2;
    let rig = index_rig_with(cfg);
    rig.sub.activate().unwrap();
    rig.sub
        .attach_index(rig.id.clone(), Arc::clone(&rig.manager), index_specSubengine())
        .unwrap();
    putSubengine(&rig, &[1, 2, 3, 4, 5]);
    let ids = entriesSubengine(&[3, 1, 3, 2, 5, 4, 1]);
    let report = rig.sub.ensure_entries(&rig.id, &ids).unwrap();
    assert_eq!(report.loaded, entriesSubengine(& [1, 3, 2, 5, 4]));
    assert!(report.failed.is_empty());
    assert!(report.absent_in_index.is_empty());
    assert!(report.bytes_moved > 0);
    assert!(report.segments_created >= 1);
    assert!(rig.backend.visible_writes.load(Ordering::SeqCst) >= 5);
}
