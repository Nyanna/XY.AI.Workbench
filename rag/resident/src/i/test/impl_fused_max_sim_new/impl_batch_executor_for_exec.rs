use crate::f::batch_executor::BatchExecutor;
use crate::a::batch_id::BatchId;
use crate::c::batch_inputs::BatchInputs;
use crate::e::batch_spec::BatchSpec;
use crate::i::impl_fused_max_sim_new::tests::exec::Exec;
use crate::a::launch_outcome::LaunchOutcome;
use crate::c::range_cursor::RangeCursor;
use crate::b::region_handle::RegionHandle;
use std::clone::Clone;
use std::result::Result;
use std::string::String;

impl BatchExecutor for Exec {
    fn launch(
        &self,
        _id: BatchId,
        spec: &BatchSpec,
        inputs: &BatchInputs,
        _queries_done: u32,
        ranges: &mut [RangeCursor],
    ) -> Result<LaunchOutcome, String> {
        assert_eq!(inputs.regions.len(), 1);
        assert_eq!(ranges.len(), 1);
        self.specs.lock().unwrap().push(spec.clone());
        self.outcome.clone()
    }
}
