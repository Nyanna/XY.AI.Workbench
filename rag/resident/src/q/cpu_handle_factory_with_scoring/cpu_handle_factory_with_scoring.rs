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
use crate::q::cpu_handle_factory_with_scoring::a::build_cpu_handle::build_cpu_handle::build_cpu_handle;
use std::boxed::Box;
use std::path::PathBuf;
use std::option::Option::Some;
pub(crate) fn cpu_handle_factory_with_scoring(
    cfg: CpuSetup,
    deps: CpuDeps,
    scoring_cache: PathBuf,
) -> HandleFactory<ResidentTask, StepOutput, ResidentTaskError, ResidentStep, (), ()> {
    Box::new(move |wiring| build_cpu_handle(cfg, deps, wiring, Some(scoring_cache)))
}
