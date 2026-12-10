use crate::f::ensure_report::EnsureReport;
use crate::a::entry_id::EntryId;
use crate::f::gpu_error::GpuError;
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
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::entries_subengine::entriesSubengine;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::index_rig_index_fn::index_rigIndex;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::index_spec_subengine::index_specSubengine;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::default::Default;
use std::sync::Arc;
use std::sync::atomic::Ordering;

#[test]
fn ensure_entries_checks_the_index_and_skips_empty_requests() {
    let rig = index_rigIndex();
    rig.sub.activate().unwrap();
    let unknown = rig.sub.ensure_entries(&rig.id, &entriesSubengine(&[1])).unwrap_err();
    assert!(
        matches!(unknown, GpuError::UnknownIndex(ref id) if * id == rig.id),
        "{unknown:?}"
    );
    rig.sub
        .attach_index(rig.id.clone(), Arc::clone(&rig.manager), index_specSubengine())
        .unwrap();
    let report = rig.sub.ensure_entries(&rig.id, &[]).unwrap();
    assert_eq!(report, EnsureReport::default());
    assert_eq!(rig.backend.visible_writes.load(Ordering::SeqCst), 0);
}
