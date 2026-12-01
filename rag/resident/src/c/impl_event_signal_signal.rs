use crate::a::cpu_state::CpuState;
use crate::b::event_signal::EventSignal;
use crate::a::lock::lock;
use std::mem::drop;
use std::ops::DerefMut;

impl EventSignal {
    pub(crate) fn signal(&self) {
        let mut done = lock(&self.state.done);
        *done = true;
        drop(done);
        self.state.cv.notify_all();
    }
}
