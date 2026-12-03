use crate::f::step_output::StepOutput;
use crate::o::handle_factory::HandleFactory;
use crate::t::build_gpu_handle::build_gpu_handle;
use crate::t::gpu_setup::GpuSetup;
use crate::t::resident_engine_types::ResidentStep;
use crate::t::resident_task::ResidentTask;
use crate::t::resident_task_error::ResidentTaskError;
use std::boxed::Box;

/// Handle factory of the resident GPU sub-engine of `cfg.ordinal`; register it under
/// `gpu_subengine_name(cfg.ordinal)`. Tokenization is not served, so the engine also needs the
/// CPU handle.
pub(crate) fn gpu_handle_factory(
    cfg: GpuSetup,
) -> HandleFactory<ResidentTask, StepOutput, ResidentTaskError, ResidentStep, (), ()> {
    Box::new(move |wiring| build_gpu_handle(cfg, wiring))
}

#[cfg(test)]
#[path = "test/gpu_handle_factory.rs"]
mod tests;
