use crate::b::item::Item;
use crate::c::ticket::Ticket;
use std::clone::Clone;

impl<M, P, R, E> Clone for Ticket<M, P, R, E> {
    fn clone(&self) -> Self {
        Ticket { item: self.item.clone() }
    }
}
