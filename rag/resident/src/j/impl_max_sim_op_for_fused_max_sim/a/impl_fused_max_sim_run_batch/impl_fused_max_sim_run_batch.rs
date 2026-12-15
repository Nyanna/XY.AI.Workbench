use crate::b::batch_error_kernel::BatchErrorKernel;
use crate::f::batch_executor::BatchExecutor;
use crate::a::batch_id::BatchId;
use crate::c::batch_inputs::BatchInputs;
use crate::g::batch_interface::BatchInterface;
use crate::b::batch_mode::BatchMode;
use crate::e::batch_spec::BatchSpec;
use crate::c::fused_io::FusedIo;
use crate::h::fused_max_sim::FusedMaxSim;
use crate::a::launch_outcome::LaunchOutcome;
use crate::c::max_sim_error::MaxSimError;
use crate::b::region_handle::RegionHandle;
use crate::c::used_range::UsedRange;
use std::ops::Fn;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::vec::Vec;
use crate::a::launch_outcome::LaunchOutcome::Hits;
use crate::a::launch_outcome::LaunchOutcome::Partial;
use crate::b::batch_mode::BatchMode::Normal;
use crate::c::max_sim_error::MaxSimError::Launch;

impl<E: BatchExecutor> FusedMaxSim<E> {
    pub(crate) fn run_batch(
        &self,
        spec: BatchSpec,
        queries_region: RegionHandle,
        scores_region: RegionHandle,
        f32_count: usize,
    ) -> Result<Vec<f32>, MaxSimError> {
        let launch = |e: String| Launch(e);
        let id: BatchId = self
            .iface
            .begin(spec, Normal)
            .map_err(|e| launch(e.to_string()))?;
        let run = (|| {
            self.iface
                .assign_ranges(id, &[scores_region])
                .map_err(|e| launch(e.to_string()))?;
            let inputs = BatchInputs {
                regions: vec![queries_region],
            };
            match self.iface.run(id, &inputs).map_err(|e| launch(e.to_string()))? {
                Hits { .. } => Ok(()),
                Partial { queries_done, .. } => {
                    Err(launch(format!("partial result after {queries_done} queries")))
                }
            }
        })();
        let ended = self.iface.end(id).map_err(|e| launch(e.to_string()));
        run?;
        ended?;
        let scores = self.io.read_scores(scores_region, f32_count).map_err(launch)?;
        if scores.len() < f32_count {
            return Err(
                Launch(
                    format!("expected {f32_count} scores, got {}", scores.len()),
                ),
            );
        }
        Ok(scores)
    }
}
