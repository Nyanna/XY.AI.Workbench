use crate::a::index_id::IndexId;
use crate::k::planner::Planner;
use std::clone::Clone;
use std::vec::Vec;

impl<D, T, E, V> Planner<D, T, E, V> {
    pub(crate) fn indexes(&self) -> Vec<IndexId> {
        self.indexes.clone()
    }
}
