use crate::a::encoder_error::EncoderError;
use crate::b::error_slot::ErrorSlot;
use crate::d::event::Event;
use std::clone::Clone;

#[derive(Clone)]
pub(crate) struct CompletionEvent {
    pub(crate) event: Event,
    pub(crate) error: ErrorSlot,
}

#[cfg(test)]
#[path = "test/completion_event.rs"]
mod tests;
