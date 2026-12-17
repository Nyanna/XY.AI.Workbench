use crate::a::entry_id::EntryId;
use crate::g::index_store::IndexStore;
use crate::r::impl_resident_index_tree::a::pending_write::PendingWrite;
use crate::p::resident_core::resident_core::ResidentCore;
use futures::future::BoxFuture;
use futures::stream::FuturesUnordered;
use std::collections::HashSet;
use crate::a::precision::Precision;
pub(crate) struct IngestBatches<'a> {
    pub(crate) core: &'a ResidentCore,
    pub(crate) store: &'a IndexStore,
    pub(crate) precision: Precision,
    pub(crate) in_flight: HashSet<EntryId>,
    pub(crate) pending: FuturesUnordered<BoxFuture<'static, PendingWrite>>,
    pub(crate) entries_written: usize,
}
