use crate::c::claim_queue::ClaimQueue;
use crate::b::item::Item;

impl<M, P, R, E> ClaimQueue<M, P, R, E> {
    pub(crate) fn meta(&self) -> &M {
        &self.item.meta
    }
}

#[cfg(test)]
#[path = "test/impl_claim_queue_meta.rs"]
mod tests;
