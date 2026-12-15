use crate::a::entry_id::EntryId;
use crate::c::task_result::TaskResult;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use crate::c::task_result::TaskResult::EntryRefs;

impl TaskResult {
    pub(crate) fn as_entry_refs(&self) -> Option<&[EntryId]> {
        match self {
            EntryRefs(v) => Some(v),
            _ => None,
        }
    }
}
