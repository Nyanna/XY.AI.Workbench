use crate::d::event::Event;
use crate::c::inner_device::InnerDevice;
use crate::c::mock_event_control::MockEventControl;
use crate::b::mock_state::MockState;
use crate::a::mock_status::MockStatus;
use std::clone::Clone;
use std::sync::Arc;
use std::sync::Condvar;
use std::sync::Mutex;

impl Event {
    pub(crate) fn mock() -> (Event, MockEventControl) {
        let state = Arc::new(MockState {
            status: Mutex::new(MockStatus::Pending),
            cv: Condvar::new(),
        });
        let event = Event {
            inner: Arc::new(InnerDevice::Mock(state.clone())),
        };
        (event, MockEventControl { state })
    }
}
