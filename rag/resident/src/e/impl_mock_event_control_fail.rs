use crate::c::mock_event_control::MockEventControl;
use crate::a::mock_status::MockStatus;
use std::convert::Into;
use std::string::String;

impl MockEventControl {
    pub(crate) fn fail(&self, cause: impl Into<String>) {
        self.set(MockStatus::Failed(cause.into()));
    }
}

#[cfg(test)]
#[path = "test/impl_mock_event_control_fail.rs"]
mod tests;
