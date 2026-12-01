use crate::h::index_shared::IndexShared;
use crate::g::table_swap::TableSwap;
use std::sync::Arc;

impl IndexShared {
    pub(crate) fn swap(&self) -> &Arc<TableSwap> {
        &self.swap
    }
}
