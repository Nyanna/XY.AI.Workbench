use crate::f::step_output::StepOutput;
use crate::l::impl_cpu_subengine_new::a::cpu_deps::CpuDeps;
use crate::o::handle_factory::HandleFactory;
use crate::t::build_cpu_handle::build_cpu_handle;
use crate::t::cpu_setup::CpuSetup;
use crate::t::resident_engine_types::ResidentStep;
use crate::t::resident_task::ResidentTask;
use crate::t::resident_task_error::ResidentTaskError;
use std::boxed::Box;

/// Handle factory of the resident CPU sub-engine; register it under `CPU_SUBENGINE_NAME`.
pub(crate) fn cpu_handle_factory(
    cfg: CpuSetup,
    deps: CpuDeps,
) -> HandleFactory<ResidentTask, StepOutput, ResidentTaskError, ResidentStep, (), ()> {
    Box::new(move |wiring| build_cpu_handle(cfg, deps, wiring))
}

#[cfg(test)]
#[path = "test/cpu_handle_factory.rs"]
mod tests;
