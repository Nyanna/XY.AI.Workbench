use crate::b::change_event::ChangeEvent;
use crate::c::subscriber::Subscriber;
use std::option::Option;
use std::time::Duration;

impl Subscriber {
    pub(crate) fn recv_timeout(&self, d: Duration) -> Option<ChangeEvent> {
        self.rx.recv_timeout(d).ok()
    }
}
