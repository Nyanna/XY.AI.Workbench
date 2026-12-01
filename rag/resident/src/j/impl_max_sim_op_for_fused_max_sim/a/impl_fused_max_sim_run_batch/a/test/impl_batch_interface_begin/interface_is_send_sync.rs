use crate::g::batch_interface::BatchInterface;
use crate::b::batch_mode::BatchMode;
#[cfg(test)]
use crate::j::impl_max_sim_op_for_fused_max_sim::a::impl_fused_max_sim_run_batch::a::impl_batch_interface_begin::tests::script_kernel::ScriptKernel;
use std::marker::Send;
use std::marker::Sync;
use std::sync::Arc;

#[test]
fn interface_is_send_sync() {
    fn check<T: Send + Sync>() {}
    check::<BatchInterface<Arc<ScriptKernel>>>();
    check::<BatchMode>();
}
