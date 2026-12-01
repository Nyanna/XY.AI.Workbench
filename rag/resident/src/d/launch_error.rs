use crate::a::launch_mode::LaunchMode;
use crate::c::table_swap_error::TableSwapError;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::string::String;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum LaunchError {
    NotAvailable { mode: LaunchMode, reason: String },
    Kernel(String),
    WarmUp(String),
    Table(TableSwapError),
}
