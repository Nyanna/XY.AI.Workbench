use crate::a::mock_status::MockStatus::Pending;
use crate::c::mock_event_control::MockEventControl;

impl MockEventControl {
    pub(crate) fn reset(&self) {
        self.set(Pending);
    }
}

#[cfg(test)]
#[path = "test/impl_mock_event_control_reset.rs"]
mod tests;
