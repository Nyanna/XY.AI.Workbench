use crate::b::map_error::MapError;
use crate::c::table_swap_error::TableSwapError;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum AbortCause {
    Table(TableSwapError),
    Map(MapError),
}
