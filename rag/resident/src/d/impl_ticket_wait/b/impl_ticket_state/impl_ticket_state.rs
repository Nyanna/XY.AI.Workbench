use crate::b::item::Item;
use crate::d::impl_ticket_wait::a::state_queue::StateQueue;
use crate::c::ticket::Ticket;

impl<M, P, R, E> Ticket<M, P, R, E> {
    pub(crate) fn state(&self) -> StateQueue {
        StateQueue::from_raw(self.item.state())
    }
}
