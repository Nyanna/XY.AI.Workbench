use crate::b::change_event::ChangeEvent;
use crate::c::subscriber::Subscriber;
use std::option::Option;

impl Subscriber {
    pub(crate) fn try_recv(&self) -> Option<ChangeEvent> {
        self.rx.try_recv().ok()
    }
}
