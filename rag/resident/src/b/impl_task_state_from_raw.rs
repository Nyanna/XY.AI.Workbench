use crate::a::task_state::TaskState::Cancelled;
use crate::a::task_state::TaskState::Claimed;
use crate::a::task_state::TaskState::Completed;
use crate::a::task_state::TaskState::Enqueued;
use crate::a::cancelled::CANCELLED;
use crate::a::claimed::CLAIMED;
use crate::a::completed::COMPLETED;
use crate::a::enqueued::ENQUEUED;
use crate::a::task_state::TaskState;

impl TaskState {
    pub(crate) fn from_raw(raw: u8) -> TaskState {
        match raw {
            ENQUEUED => Enqueued,
            CLAIMED => Claimed,
            COMPLETED => Completed,
            CANCELLED => Cancelled,
            other => panic!("task state holds invalid value {other}"),
        }
    }
}
