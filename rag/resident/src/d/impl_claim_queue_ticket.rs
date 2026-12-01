use crate::c::claim_queue::ClaimQueue;
use crate::b::item::Item;
use crate::c::ticket::Ticket;
use std::clone::Clone;

impl<M, P, R, E> ClaimQueue<M, P, R, E> {
    pub(crate) fn ticket(&self) -> Ticket<M, P, R, E> {
        Ticket { item: self.item.clone() }
    }
}
