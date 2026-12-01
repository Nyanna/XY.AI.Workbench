use crate::d::index::Index;
use crate::a::index_id::IndexId;
use crate::f::index_manager::IndexManager;
use crate::d::reference_index::ReferenceIndex;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::rig_index_ops::RigIndexOps;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::assemble::assemble;
use std::clone::Clone;
use std::sync::Arc;

pub(crate) fn rigIndexOps(capacity: u64) -> RigIndexOps {
    let r = assemble(Arc::new(IndexManager::new(IndexId::new("test"))), capacity);
    assert!(r.manager.attach(Arc::clone(& r.index) as Arc < dyn Index >));
    r
}
