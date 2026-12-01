use crate::b::event_signal::EventSignal;
use crate::c::signal_on_drop::SignalOnDrop;
use std::ops::Drop;

impl Drop for SignalOnDrop {
    fn drop(&mut self) {
        self.0.signal();
    }
}
