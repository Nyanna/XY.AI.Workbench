use crate::a::clock::Clock;
use crate::a::d_type_d::DTypeD;
use crate::l::impl_measure_for_gpu_measurer::d::impl_gpu_measurer_warm_up::a::gpu_warmup_ns::GPU_WARMUP_NS;
use crate::i::gpu_measurer::GpuMeasurer;
use crate::f::gpu_state_gpu::GpuStateGpu;
use crate::b::hooks::Hooks;
use crate::a::measure_config::MeasureConfig;
use crate::e::measure_error::MeasureError;
use crate::a::pending_tasks::PendingTasks;
use crate::l::impl_measure_for_gpu_measurer::a::warm::Warm;
use crate::a::lock::lock;
use crate::l::impl_measure_for_gpu_measurer::a::warm::Warm::Done;
use crate::l::impl_measure_for_gpu_measurer::a::warm::Warm::Interrupted;
use std::cmp::Ord;
use std::result::Result::Ok;
use std::result::Result;

impl<const DIM: usize> GpuMeasurer<DIM> {
    /// Dense-dot work for at least `GPU_WARMUP_NS` of clock time, in groups of one launch that
    /// fill at most the chunk budget. Runs once per instance.
    pub(crate) fn warm_up(
        &self,
        dtype: DTypeD,
        n: usize,
        interruptible: bool,
    ) -> Result<Warm, MeasureError> {
        if lock(&self.state).warmed {
            return Ok(Done);
        }
        let docs = self.docs as usize;
        let chunk = self.cfg.chunk_budget_ns as f64;
        let clock = &self.hooks.clock;
        let began = clock.now_ns();
        let mut slots = docs.min(WARMUP_PILOT_SLOTS);
        for _ in 0..MAX_WARMUP_GROUPS {
            let ns = self.timed_launch(dtype, n, 0..slots as u32)?;
            if clock.now_ns().saturating_sub(began) >= GPU_WARMUP_NS {
                break;
            }
            if interruptible && self.hooks.pending.productive_waiting() {
                return Ok(Interrupted);
            }
            let per_slot = ns / slots as f64;
            slots = ((chunk / per_slot).floor() as usize).clamp(1, docs);
        }
        lock(&self.state).warmed = true;
        Ok(Done)
    }
}

/// Upper bound of warm-up groups, in case the clock never advances.
pub(crate) const MAX_WARMUP_GROUPS: usize = 100_000;

/// Slots of the first warm-up launch, before the launch rate is known.
pub(crate) const WARMUP_PILOT_SLOTS: usize = 64;
