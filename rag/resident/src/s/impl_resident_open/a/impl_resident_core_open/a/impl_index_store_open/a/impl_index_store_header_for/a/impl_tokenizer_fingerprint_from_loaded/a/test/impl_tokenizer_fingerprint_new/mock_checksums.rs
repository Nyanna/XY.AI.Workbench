use crate::a::entry_id::EntryId;
use std::option::Option;
use std::result::Result;
use std::string::String;
use std::sync::Mutex;
use std::vec::Vec;

pub(crate) struct MockChecksums {
    pub(crate) stored: Mutex<Result<Vec<(EntryId, u64)>, String>>,
    pub(crate) fail_for: Mutex<Option<EntryId>>,
}
