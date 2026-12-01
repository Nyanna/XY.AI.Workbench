use crate::d::event::Event;
use crate::b::event_error::EventError;
use std::result::Result::Ok;

pub(crate) fn is_done(event: &Event) -> bool {
    matches!(event.is_complete(), Ok(true))
}
