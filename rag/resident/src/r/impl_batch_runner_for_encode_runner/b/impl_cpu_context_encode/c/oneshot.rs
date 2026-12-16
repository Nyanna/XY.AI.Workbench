use crate::a::encoder_error::EncoderError;
use crate::r::impl_batch_runner_for_encode_runner::b::impl_cpu_context_encode::a::task_outcome::TaskOutcome;
use crate::r::impl_batch_runner_for_encode_runner::b::impl_cpu_context_encode::b::task_sender::TaskSender;
use std::sync::mpsc;

pub(crate) fn oneshot() -> (TaskSender, TaskReceiver) {
    mpsc::sync_channel(1)
}

pub(crate) type TaskReceiver = mpsc::Receiver<TaskOutcome>;

#[cfg(test)]
#[path = "test/oneshot.rs"]
mod tests;
