use crate::a::entry_id::EntryId;
use std::clone::Clone;
use std::marker::Copy;

#[derive(Debug, Clone, Copy)]
pub(crate) struct HitResult {
    pub(crate) id: EntryId,
    pub(crate) score: f32,
    pub(crate) stale: bool,
}
