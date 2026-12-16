use crate::a::index_op_error::IndexOpError::Transfer;
use std::sync::atomic::Ordering::SeqCst;
use crate::f::ensure_report::EnsureReport;
use crate::c::entry_set::EntrySet;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::fake_services::FakeServices;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::a::index_op_error::IndexOpError;
use crate::n::index_operations::IndexOperations;
use crate::h::loaded_queue::LoadedQueue;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::mib_index::MIBIndex;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::rig_index_ops::RigIndexOps;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::switch_sink::SwitchSink;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::rig_index_ops_fn::rigIndexOps;
use std::convert::Into;
use std::result::Result::Err;
use std::result::Result;

#[test]
fn publish_error_does_not_hide_the_operation_error() {
    let r = rigIndexOps(MIBIndex);
    r.put(1..=3);
    r.services.sink.fail.store(true, SeqCst);
    let err = r
        .ops
        .load(|_, _| -> Result<(), IndexOpError> {
            r.gpu.ensure(&r.range(1..=3))?;
            Err(Transfer("op failed".into()))
        })
        .unwrap_err();
    assert_eq!(err, Transfer("op failed".into()));
}
