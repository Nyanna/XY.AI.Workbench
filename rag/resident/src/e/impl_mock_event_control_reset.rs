use crate::c::mock_event_control::MockEventControl;
use crate::a::mock_status::MockStatus;

impl MockEventControl {
    pub(crate) fn reset(&self) {
        self.set(MockStatus::Pending);
    }
}

#[cfg(test)]
#[path = "test/impl_mock_event_control_reset.rs"]
mod tests;
