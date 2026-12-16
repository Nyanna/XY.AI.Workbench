use crate::b::doorbell::Doorbell;
use crate::c::doorbell_error::DoorbellError;
use crate::d::event::Event;
use crate::b::event_error::EventError;
use crate::c::gap::Gap;
use crate::c::doorbell_error::DoorbellError::Event as DoorbellErrorEvent;
use std::option::Option;
use std::result::Result;

impl Doorbell {
    /// Waits for `event`, then behaves like `poll`.
    pub(crate) fn wait(&mut self, event: &Event) -> Result<Option<Gap<'_>>, DoorbellError> {
        event.wait().map_err(DoorbellErrorEvent)?;
        self.poll()
    }
}
