use crate::f::batch_executor::BatchExecutor;
use crate::a::batch_id::BatchId;
use crate::c::batch_inputs::BatchInputs;
use crate::e::batch_spec::BatchSpec;
use crate::a::launch_outcome::LaunchOutcome;
use crate::c::range_cursor::RangeCursor;
use crate::a::range_full::RangeFull;
use crate::b::region_handle::RegionHandle;
use crate::j::impl_max_sim_op_for_fused_max_sim::a::impl_fused_max_sim_run_batch::a::impl_batch_interface_begin::tests::script_kernel::ScriptKernel;
use std::iter::Iterator;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::sync::Arc;
use crate::a::launch_outcome::LaunchOutcome::Hits;

impl BatchExecutor for Arc<ScriptKernel> {
    fn launch(
        &self,
        _id: BatchId,
        spec: &BatchSpec,
        _inputs: &BatchInputs,
        queries_done: u32,
        ranges: &mut [RangeCursor],
    ) -> Result<LaunchOutcome, String> {
        self.calls.lock().unwrap().push((
            queries_done,
            ranges.iter().map(|r| r.region().len()).collect(),
            spec.time_budget,
        ));
        for r in ranges.iter_mut() {
            let _ = r.advance(self.write);
        }
        self.outcomes.lock().unwrap().pop_front().unwrap_or(Ok(Hits { hits: 0 }))
    }
}
