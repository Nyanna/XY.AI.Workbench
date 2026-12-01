use crate::a::mock_status::MockStatus;
use std::sync::Condvar;
use std::sync::Mutex;

#[derive(Debug)]
pub(crate) struct MockState {
    pub(crate) status: Mutex<MockStatus>,
    pub(crate) cv: Condvar,
}
