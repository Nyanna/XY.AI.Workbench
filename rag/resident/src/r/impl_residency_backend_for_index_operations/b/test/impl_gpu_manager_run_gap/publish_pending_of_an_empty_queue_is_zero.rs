use crate::a::index_op_error::IndexOpError;
use crate::n::index_operations::IndexOperations;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::mib_index::MIBIndex;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::rig_index_ops::RigIndexOps;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::rig_index_ops_fn::rigIndexOps;
use std::result::Result::Ok;

#[test]
fn publish_pending_of_an_empty_queue_is_zero() {
    let r = rigIndexOps(MIBIndex);
    assert_eq!(r.ops.publish_pending(), Ok(0));
}
