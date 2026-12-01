use crate::a::encoder_error::EncoderError;
use crate::l::impl_cpu_context_encode::c::oneshot::a::task_receiver::TaskReceiver;
use crate::l::impl_cpu_context_encode::b::task_sender::TaskSender;
use std::sync::mpsc;

pub(crate) fn oneshot() -> (TaskSender, TaskReceiver) {
    mpsc::sync_channel(1)
}
