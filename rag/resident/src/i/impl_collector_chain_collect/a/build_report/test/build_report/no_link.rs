use crate::a::entry_id::EntryId;
use std::option::Option::None;
use std::option::Option;
use std::string::String;

pub(crate) fn no_link(_: EntryId) -> Option<String> {
    None
}
