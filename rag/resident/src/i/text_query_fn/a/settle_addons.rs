use crate::b::addon_error::AddonError;
use crate::a::stage_addons::StageAddons;
use crate::f::task::Task;
use crate::a::task_error::TaskError;
use crate::b::addon_error::AddonError::TaskFailed;
use crate::a::task_error::TaskError::Failed;
use std::fmt::Debug;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

pub(crate) async fn settleAddons<'a, D, T, E: Debug>(
    task: &'a Task<D, T, E>,
    stage: StageAddons,
) -> Result<&'a T, AddonError> {
    match task.wait().await {
        Ok(output) => Ok(output),
        Err(TaskError::Cancelled) => Err(AddonError::Cancelled { stage }),
        Err(Failed(e)) => {
            Err(TaskFailed {
                stage,
                message: format!("{:?}", e),
            })
        }
    }
}
