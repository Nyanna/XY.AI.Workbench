use crate::a::launch_outcome::LaunchOutcome;
#[cfg(test)]
use crate::j::impl_max_sim_op_for_fused_max_sim::a::impl_fused_max_sim_run_batch::a::impl_batch_interface_begin::tests::script_kernel::ScriptKernel;
use std::convert::Into;
use std::result::Result;
use std::string::String;
use std::sync::Arc;
use std::sync::Mutex;
use std::vec::Vec;

pub(crate) fn scriptedKernel(write: u64, outcomes: Vec<Result<LaunchOutcome, String>>) -> Arc<ScriptKernel> {
    Arc::new(ScriptKernel {
        outcomes: Mutex::new(outcomes.into()),
        calls: Mutex::new(Vec::new()),
        write,
    })
}
