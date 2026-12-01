use crate::a::cancelled::CANCELLED;
use crate::a::claimed::CLAIMED;
use crate::a::completed::COMPLETED;
use crate::a::enqueued::ENQUEUED;
use crate::a::task_state::TaskState;

impl TaskState {
    pub(crate) fn from_raw(raw: u8) -> TaskState {
        match raw {
            ENQUEUED => TaskState::Enqueued,
            CLAIMED => TaskState::Claimed,
            COMPLETED => TaskState::Completed,
            CANCELLED => TaskState::Cancelled,
            other => panic!("task state holds invalid value {other}"),
        }
    }
}
