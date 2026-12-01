use crate::e::completion_event::CompletionEvent;
use crate::d::event::Event;

impl CompletionEvent {
    pub(crate) fn event(&self) -> &Event {
        &self.event
    }
}
