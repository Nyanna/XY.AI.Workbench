use crate::b::item::Item;
use std::sync::Arc;

/// Producer-side handle to one item.
pub(crate) struct Ticket<M, P, R, E> {
    pub(crate) item: Arc<Item<M, P, R, E>>,
}
