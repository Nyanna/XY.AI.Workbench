use crate::a::stamp::Stamp;
use crate::c::stamp_observer::StampObserver;
use crate::b::stamp_signal::StampSignal;

impl StampObserver {
    pub(crate) fn current(&self) -> Stamp {
        self.signal.current()
    }
}
