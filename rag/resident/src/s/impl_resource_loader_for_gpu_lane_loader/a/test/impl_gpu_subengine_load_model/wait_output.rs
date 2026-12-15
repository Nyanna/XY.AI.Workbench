use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::g::resident_task_handle::ResidentTaskHandle;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::a::task_error::TaskError;
use std::clone::Clone;
use std::result::Result;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;
use crate::a::task_error::TaskError::Cancelled;
use crate::a::task_error::TaskError::Failed;
use futures::executor::block_on;
use std::sync::mpsc::channel;
use std::thread::spawn;

/// Result of `task`; fails the test if the task does not finish within 120 s.
pub(crate) fn wait_output(task: ResidentTaskHandle) -> Result<StepOutput, TaskError<ResidentTaskError>> {
    let (sender, receiver) = channel();
    spawn(move || {
        let result = block_on(task.wait()).cloned().map_err(|e| match e {
            Cancelled => Cancelled,
            Failed(error) => Failed(error.clone()),
        });
        let _ = sender.send(result);
    });
    receiver.recv_timeout(Duration::from_secs(120)).expect("the task did not finish within 120 s")
}
