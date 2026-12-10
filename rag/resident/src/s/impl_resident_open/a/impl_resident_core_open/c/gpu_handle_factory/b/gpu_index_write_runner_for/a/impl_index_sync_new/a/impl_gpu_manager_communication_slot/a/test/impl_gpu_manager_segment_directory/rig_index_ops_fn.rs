use crate::d::index::Index;
use crate::a::index_id::IndexId;
use crate::f::index_manager::IndexManager;
use crate::d::reference_index::ReferenceIndex;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::rig_index_ops::RigIndexOps;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::assemble::assemble;
use std::clone::Clone;
use std::sync::Arc;

pub(crate) fn rigIndexOps(capacity: u64) -> RigIndexOps {
    let r = assemble(Arc::new(IndexManager::new(IndexId::new("test"))), capacity);
    assert!(r.manager.attach(Arc::clone(& r.index) as Arc < dyn Index >));
    r
}
