use crate::a::launch_outcome::LaunchOutcome::Hits;
use crate::f::batch_executor::BatchExecutor;
use crate::a::batch_id::BatchId;
use crate::c::batch_inputs::BatchInputs;
use crate::e::batch_spec::BatchSpec;
use crate::j::impl_max_sim_op_for_fused_max_sim::a::impl_fused_max_sim_run_batch::a::impl_batch_interface_begin::tests::gate_kernel::GateKernel;
use crate::a::launch_outcome::LaunchOutcome;
use crate::c::range_cursor::RangeCursor;
use std::ops::Deref;
use std::ops::DerefMut;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::sync::Arc;

impl BatchExecutor for Arc<GateKernel> {
    fn launch(
        &self,
        _id: BatchId,
        _spec: &BatchSpec,
        _inputs: &BatchInputs,
        _queries_done: u32,
        _ranges: &mut [RangeCursor],
    ) -> Result<LaunchOutcome, String> {
        *self.entered.0.lock().unwrap() = true;
        self.entered.1.notify_all();
        let mut released = self.release.0.lock().unwrap();
        while !*released {
            released = self.release.1.wait(released).unwrap();
        }
        Ok(Hits { hits: 1 })
    }
}
