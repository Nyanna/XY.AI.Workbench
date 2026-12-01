use crate::b::entry_ref::EntryRef;
use std::collections::HashMap;
use std::default::Default;

#[derive(Default)]
pub(crate) struct Bindings {
    pub(crate) forward: HashMap<u32, EntryRef>,
    pub(crate) backward: HashMap<EntryRef, u32>,
}
