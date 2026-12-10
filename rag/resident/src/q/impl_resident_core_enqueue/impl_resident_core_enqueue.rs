use crate::o::engine::Engine;
use crate::b::engine_error::EngineError;
use crate::l::engine_step::EngineStep;
use crate::p::resident_core::resident_core::ResidentCore;
use crate::a::resident_error::ResidentError;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::g::resident_task_handle::ResidentTaskHandle;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::a::task_params::TaskParams;
use crate::a::task_result_kind::TaskResultKind;
use crate::c::resident_engine_error::resident_engine_error;
use std::default::Default;
use std::result::Result::Ok;
use std::result::Result;

impl ResidentCore {
    pub(crate) fn enqueue(
        &self,
        task: ResidentTask,
    ) -> Result<(TaskResultKind, ResidentTaskHandle), ResidentError> {
        let kind = task.result_kind(self.dimension);
        let handle = self
            .engine
            .enqueue(task, TaskParams::default())
            .map_err(resident_engine_error)?;
        Ok((kind, handle))
    }
}
