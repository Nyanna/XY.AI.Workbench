use crate::d::impl_ticket_wait::a::state_queue::StateQueue::Abandoned;
use crate::d::impl_ticket_wait::a::state_queue::StateQueue::Failed;
use crate::d::impl_ticket_wait::a::state_queue::StateQueue::Pending;
use crate::d::impl_ticket_wait::a::state_queue::StateQueue::Running;
use crate::d::impl_ticket_wait::a::state_queue::StateQueue::Succeeded;
use crate::a::failed::FAILED;
use crate::a::pending_queue::PENDINGQueue;
use crate::a::running::RUNNING;
use crate::a::succeeded::SUCCEEDED;
use crate::d::impl_ticket_wait::a::state_queue::StateQueue;

impl StateQueue {
    pub(crate) fn from_raw(raw: u8) -> StateQueue {
        match raw {
            PENDINGQueue => Pending,
            RUNNING => Running,
            SUCCEEDED => Succeeded,
            FAILED => Failed,
            _ => Abandoned,
        }
    }
}
