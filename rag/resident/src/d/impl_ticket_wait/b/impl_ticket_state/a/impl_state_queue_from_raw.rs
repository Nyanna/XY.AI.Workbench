use crate::a::failed::FAILED;
use crate::a::pending_queue::PENDINGQueue;
use crate::a::running::RUNNING;
use crate::a::succeeded::SUCCEEDED;
use crate::d::impl_ticket_wait::a::state_queue::StateQueue;

impl StateQueue {
    pub(crate) fn from_raw(raw: u8) -> StateQueue {
        match raw {
            PENDINGQueue => StateQueue::Pending,
            RUNNING => StateQueue::Running,
            SUCCEEDED => StateQueue::Succeeded,
            FAILED => StateQueue::Failed,
            _ => StateQueue::Abandoned,
        }
    }
}
