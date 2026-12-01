use crate::a::index_id::IndexId;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ManagerStatus {
    pub(crate) index_id: IndexId,
    pub(crate) attached: bool,
    pub(crate) active: bool,
    pub(crate) resident_entries: usize,
}
