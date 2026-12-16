use std::sync::mpsc::SyncSender;
use crate::r::impl_batch_runner_for_encode_runner::b::impl_cpu_context_encode::a::task_outcome::TaskOutcome;

pub(crate) type TaskSender = SyncSender<TaskOutcome>;
