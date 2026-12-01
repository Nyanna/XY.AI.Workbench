use crate::f::batch_executor::BatchExecutor;
use crate::a::batch_id::BatchId;
use crate::c::batch_inputs::BatchInputs;
use crate::e::batch_spec::BatchSpec;
use crate::a::launch_outcome::LaunchOutcome;
#[cfg(test)]
use crate::j::impl_max_sim_op_for_fused_max_sim::a::impl_fused_max_sim_run_batch::a::impl_batch_interface_begin::tests::panic_exec::PanicExec;
use crate::c::range_cursor::RangeCursor;
use std::result::Result;
use std::string::String;

impl BatchExecutor for PanicExec {
    fn launch(
        &self,
        _id: BatchId,
        _spec: &BatchSpec,
        _inputs: &BatchInputs,
        _queries_done: u32,
        _ranges: &mut [RangeCursor],
    ) -> Result<LaunchOutcome, String> {
        panic!("boom");
    }
}
