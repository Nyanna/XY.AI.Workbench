use crate::a::task_params::TaskParams;
use crate::f::task::Task;
use crate::t::resident_engine_types::ResidentTaskHandle;
use crate::t::resident_task::ResidentTask;

pub(crate) fn task_handle(data: ResidentTask) -> ResidentTaskHandle {
    Task::new(data, TaskParams::default())
}
