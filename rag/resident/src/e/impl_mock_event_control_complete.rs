use crate::c::mock_event_control::MockEventControl;
use crate::a::mock_status::MockStatus;
use crate::a::mock_status::MockStatus::Complete;

impl MockEventControl {
    pub(crate) fn complete(&self) {
        self.set(Complete);
    }
}
