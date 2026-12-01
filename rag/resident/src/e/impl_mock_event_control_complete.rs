use crate::c::mock_event_control::MockEventControl;
use crate::a::mock_status::MockStatus;

impl MockEventControl {
    pub(crate) fn complete(&self) {
        self.set(MockStatus::Complete);
    }
}
