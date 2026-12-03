use crate::a::task_error::TaskError;
use crate::f::step_output::StepOutput;
use crate::t::resident_engine_types::ResidentTaskHandle;
use crate::t::resident_task_error::ResidentTaskError;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

/// Result of `task`; fails the test if the task does not finish within 120 s.
pub(crate) fn wait_output(task: ResidentTaskHandle) -> Result<StepOutput, TaskError<ResidentTaskError>> {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let result = futures::executor::block_on(task.wait()).cloned().map_err(|e| match e {
            TaskError::Cancelled => TaskError::Cancelled,
            TaskError::Failed(error) => TaskError::Failed(error.clone()),
        });
        let _ = sender.send(result);
    });
    receiver.recv_timeout(Duration::from_secs(120)).expect("the task did not finish within 120 s")
}
