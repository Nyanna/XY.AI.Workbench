use crate::a::cpu_state::CpuState;
use crate::d::event::Event;
use crate::b::event_signal::EventSignal;
use crate::c::inner_device::InnerDevice;
use std::clone::Clone;
use std::sync::Arc;
use std::sync::Condvar;
use std::sync::Mutex;
use crate::c::inner_device::InnerDevice::Cpu;

impl Event {
    pub(crate) fn cpu() -> (Event, EventSignal) {
        let state = Arc::new(CpuState {
            done: Mutex::new(false),
            cv: Condvar::new(),
        });
        let event = Event {
            inner: Arc::new(Cpu(state.clone())),
        };
        (event, EventSignal { state })
    }
}
