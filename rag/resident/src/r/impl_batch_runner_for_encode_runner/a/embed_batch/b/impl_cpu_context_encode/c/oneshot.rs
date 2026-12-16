use crate::a::encoder_error::EncoderError;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::a::task_outcome::TaskOutcome;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::b::task_sender::TaskSender;
use std::sync::mpsc::Receiver;
use std::sync::mpsc::sync_channel;

pub(crate) fn oneshot() -> (TaskSender, TaskReceiver) {
    sync_channel(1)
}

pub(crate) type TaskReceiver = Receiver<TaskOutcome>;

#[cfg(test)]
#[path = "test/oneshot.rs"]
mod tests;
