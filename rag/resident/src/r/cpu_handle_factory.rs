use crate::i::cpu_deps::CpuDeps;
use crate::j::cpu_setup::CpuSetup;
use crate::l::engine_step::EngineStep;
use crate::n::engine_wiring::EngineWiring;
use crate::o::handle_factory::HandleFactory;
use crate::m::resident_step::ResidentStep;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::f::step_output::StepOutput;
use crate::j::subengine_handle::SubengineHandle;
use crate::q::cpu_handle_factory_with_scoring::cpu_handle_factory_with_scoring::cpu_handle_factory_with_scoring;
use std::option::Option::None;

pub(crate) fn cpu_handle_factory(
    cfg: CpuSetup,
    deps: CpuDeps,
) -> HandleFactory<ResidentTask, StepOutput, ResidentTaskError, ResidentStep, (), ()> {
    cpu_handle_factory_with_scoring(cfg, deps, None)
}
