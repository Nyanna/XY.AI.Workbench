use crate::d::event::Event;
use crate::c::inner_device::InnerDevice;
use crate::c::mock_event_control::MockEventControl;
use crate::b::mock_state::MockState;
use crate::a::mock_status::MockStatus;
use std::clone::Clone;
use std::sync::Arc;
use std::sync::Condvar;
use std::sync::Mutex;
use crate::a::mock_status::MockStatus::Pending;
use crate::c::inner_device::InnerDevice::Mock;

impl Event {
    pub(crate) fn mock() -> (Event, MockEventControl) {
        let state = Arc::new(MockState {
            status: Mutex::new(Pending),
            cv: Condvar::new(),
        });
        let event = Event {
            inner: Arc::new(Mock(state.clone())),
        };
        (event, MockEventControl { state })
    }
}
