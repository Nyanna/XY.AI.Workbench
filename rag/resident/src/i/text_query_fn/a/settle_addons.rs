use crate::b::addon_error::AddonError;
use crate::a::stage_addons::StageAddons;
use crate::f::task::Task;
use crate::a::task_error::TaskError;
use std::fmt;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

pub(crate) async fn settleAddons<'a, D, T, E: fmt::Debug>(
    task: &'a Task<D, T, E>,
    stage: StageAddons,
) -> Result<&'a T, AddonError> {
    match task.wait().await {
        Ok(output) => Ok(output),
        Err(TaskError::Cancelled) => Err(AddonError::Cancelled { stage }),
        Err(TaskError::Failed(e)) => {
            Err(AddonError::TaskFailed {
                stage,
                message: format!("{:?}", e),
            })
        }
    }
}
