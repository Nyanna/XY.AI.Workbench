use crate::a::encoder_error::EncoderError::Device;
use crate::e::completion_event::CompletionEvent;
use crate::a::encoder_error::EncoderError;
use crate::d::event::Event;
use crate::b::event_error::EventError;
use crate::a::lock::lock;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;

impl CompletionEvent {
    pub(crate) fn wait(&self) -> Result<(), EncoderError> {
        self.event.wait().map_err(|e| Device(e.to_string()))?;
        match lock(&self.error).take() {
            Some(e) => Err(e),
            None => Ok(()),
        }
    }
}
