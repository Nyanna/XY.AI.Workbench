use crate::l::engine_step::EngineStep;
use crate::n::engine_wiring::EngineWiring;
use crate::j::gpu_setup::GpuSetup;
use crate::o::handle_factory::HandleFactory;
use crate::m::resident_step::ResidentStep;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::f::step_output::StepOutput;
use crate::j::subengine_handle::SubengineHandle;
use std::option::Option::None;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::build_gpu_handle::build_gpu_handle;
use std::boxed::Box;
pub(crate) fn gpu_handle_factory(
    cfg: GpuSetup,
) -> HandleFactory<ResidentTask, StepOutput, ResidentTaskError, ResidentStep, (), ()> {
    Box::new(move |wiring| build_gpu_handle(cfg, wiring, None))
}
