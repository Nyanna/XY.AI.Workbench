use crate::a::raw_entry::RawEntry;
use std::string::String;
use std::vec::Vec;

/// Header entries in file order; duplicate keys are rejected while parsing.
pub(crate) struct RawHeader(pub(crate) Vec<(String, RawEntry)>);
