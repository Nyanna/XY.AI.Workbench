use crate::b::entry_metadata::EntryMetadata;
use std::default::Default;
use std::sync::Mutex;
use std::sync::atomic::AtomicUsize;
use std::vec::Vec;

#[derive(Default)]
pub(crate) struct MockTarget {
    pub(crate) calls: AtomicUsize,
    pub(crate) fail: bool,
    pub(crate) short: bool,
    pub(crate) seen: Mutex<Vec<EntryMetadata>>,
}
