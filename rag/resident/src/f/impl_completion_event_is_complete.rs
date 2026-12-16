use crate::a::encoder_error::EncoderError::Device;
use crate::e::completion_event::CompletionEvent;
use crate::a::encoder_error::EncoderError;
use crate::d::event::Event;
use crate::b::event_error::EventError;
use std::result::Result;
use std::string::ToString;

impl CompletionEvent {
    pub(crate) fn is_complete(&self) -> Result<bool, EncoderError> {
        self.event.is_complete().map_err(|e| Device(e.to_string()))
    }
}
