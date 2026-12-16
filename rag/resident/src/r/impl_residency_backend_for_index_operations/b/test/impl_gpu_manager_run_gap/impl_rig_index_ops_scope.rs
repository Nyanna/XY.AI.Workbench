use crate::d::scope::Scope::Set;
use crate::c::entry_set::EntrySet;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::rig_index_ops::RigIndexOps;
use crate::d::scope::Scope;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::set::set;

impl RigIndexOps {
    pub(crate) fn scope(&self, ids: &[u64]) -> Scope {
        Set(set(ids))
    }
}
