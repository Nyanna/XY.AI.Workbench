use crate::a::access_kind::AccessKind;
use crate::a::backing::Backing;
use crate::b::decoded_batch::DecodedBatch;
use crate::b::entry_index::EntryIndex;
use crate::a::file_info::FileInfo;
use crate::a::stamp_counter::StampCounter;
use std::result::Result;
use std::string::String;
use std::sync::Arc;
use std::sync::OnceLock;
use std::vec::Vec;

pub(crate) struct LoadedIndex {
    pub(crate) info: FileInfo,
    pub(crate) access: AccessKind,
    pub(crate) backing: Backing,
    pub(crate) entries: Vec<EntryIndex>,
    pub(crate) counter: Arc<StampCounter>,
    pub(crate) batches: Vec<OnceLock<Result<DecodedBatch, String>>>,
}
