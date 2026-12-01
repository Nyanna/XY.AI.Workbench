use crate::b::item::Item;
use crate::c::ticket::Ticket;

impl<M, P, R, E> Ticket<M, P, R, E> {
    pub(crate) fn meta(&self) -> &M {
        &self.item.meta
    }
}
