use crate::d::impl_ticket_wait::a::state_queue::StateQueue;

impl StateQueue {
    pub(crate) fn is_final(self) -> bool {
        matches!(self, StateQueue::Succeeded | StateQueue::Failed | StateQueue::Abandoned)
    }
}
