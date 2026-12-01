use crate::c::check_file::a::check_reason::CheckReason;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::string::String;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ChangeCheck {
    Unchanged,
    /// A content check is required. `diagnostic` is a German log text, never empty.
    ContentCheckRequired { reason: CheckReason, diagnostic: String },
}
