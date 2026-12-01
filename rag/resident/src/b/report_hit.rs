use crate::a::entry_id::EntryId;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::option::Option;
use std::string::String;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ReportHit {
    pub(crate) entry_id: EntryId,
    pub(crate) score: f32,
    pub(crate) stale: bool,
    pub(crate) source_link: Option<String>,
}
