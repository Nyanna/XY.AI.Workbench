use crate::a::mock_status::MockStatus::Complete;
use crate::c::mock_event_control::MockEventControl;

impl MockEventControl {
    pub(crate) fn complete(&self) {
        self.set(Complete);
    }
}
