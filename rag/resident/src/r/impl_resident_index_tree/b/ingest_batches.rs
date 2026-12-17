use crate::a::entry_id::EntryId;
use crate::g::index_store::IndexStore;
use crate::r::impl_resident_index_tree::a::pending_write::PendingWrite;
use crate::p::resident_core::resident_core::ResidentCore;
use futures::future::BoxFuture;
use futures::stream::FuturesUnordered;
use std::collections::HashSet;
use crate::a::precision::Precision;
use crate::r::impl_resident_index_tree::a::index_progress::IndexProgress;
use std::ops::FnMut;
pub(crate) struct IngestBatches<'a> {
    pub(crate) core: &'a ResidentCore,
    pub(crate) store: &'a IndexStore,
    pub(crate) precision: Precision,
    pub(crate) in_flight: HashSet<EntryId>,
    pub(crate) pending: FuturesUnordered<BoxFuture<'static, PendingWrite>>,
    pub(crate) progress: IndexProgress,
    pub(crate) observe: &'a mut dyn FnMut(IndexProgress),
}
