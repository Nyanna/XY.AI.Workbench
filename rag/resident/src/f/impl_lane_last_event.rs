use crate::d::event::Event;
use crate::e::lane::Lane;
use crate::a::lock::lock;
use std::clone::Clone;
use std::option::Option;

impl Lane {
    pub(crate) fn last_event(&self) -> Option<Event> {
        lock(&self.last_event).clone()
    }
}
