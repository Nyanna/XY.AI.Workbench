#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::fake_services::FakeServices;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::h::loaded_queue::LoadedQueue;
use crate::n::impl_gpu_manager_write_back::a::mirror_item::MirrorItem;
use crate::n::impl_gpu_manager_write_back::a::mirror_report::MirrorReport;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::missing_index::MissingIndex;
use crate::b::slot_ref::SlotRef;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::build_fixture::buildFixture;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::item_fn::item;
use std::option::Option::None;
use std::sync::Arc;

#[test]
fn write_back_needs_the_index() {
    let (_services, _queue, manager) = buildFixture(Arc::new(MissingIndex));
    let err = manager.write_back(&[item(1, 2, 1.0, None)]).unwrap_err();
    assert!(matches!(err, GpuManagerError::Index(_)));
}
