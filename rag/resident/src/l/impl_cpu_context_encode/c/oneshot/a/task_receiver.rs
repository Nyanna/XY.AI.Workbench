use crate::l::impl_cpu_context_encode::a::task_outcome::TaskOutcome;
use std::sync::mpsc;

pub(crate) type TaskReceiver = mpsc::Receiver<TaskOutcome>;
