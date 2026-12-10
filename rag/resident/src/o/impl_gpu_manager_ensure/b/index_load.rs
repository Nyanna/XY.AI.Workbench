use crate::a::entry_id::EntryId;
use crate::c::loaded_entry::LoadedEntry;
use crate::o::impl_gpu_manager_ensure::a::loaded_load::LoadedLoad;
use crate::c::resolve_error::ResolveError;
use std::clone::Clone;
use std::result::Result;

#[derive(Debug, Clone)]
pub(crate) struct IndexLoad<I> {
    pub(crate) index: I,
    pub(crate) result: Result<LoadedLoad, ResolveError>,
}
