use crate::b::mock_state::MockState;
use std::clone::Clone;
use std::sync::Arc;

#[derive(Clone, Debug)]
pub(crate) struct MockEventControl {
    pub(crate) state: Arc<MockState>,
}
