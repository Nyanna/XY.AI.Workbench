use crate::b::live::Live;
use std::clone::Clone;

#[derive(Clone)]
pub(crate) enum SlotEntry {
    Live(Live),
    Tombstone,
}
