use crate::c::mock_event_control::MockEventControl;
use crate::b::mock_state::MockState;
use crate::a::mock_status::MockStatus;
use crate::a::lock::lock;
use std::ops::DerefMut;

impl MockEventControl {
    pub(crate) fn set(&self, status: MockStatus) {
        *lock(&self.state.status) = status;
        self.state.cv.notify_all();
    }
}
