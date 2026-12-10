use crate::a::entry_id::EntryId;
use crate::g::index_store::IndexStore;
use crate::r::impl_resident_index_tree::b::ingest_batches::IngestBatches;
use crate::p::resident_core::resident_core::ResidentCore;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::a::task_result_kind::TaskResultKind;
use futures::stream::FuturesUnordered;
use std::collections::HashSet;

impl<'a> IngestBatches<'a> {
    pub(crate) fn new(core: &'a ResidentCore, store: &'a IndexStore) -> Self {
        Self {
            core,
            store,
            in_flight: HashSet::new(),
            pending: FuturesUnordered::new(),
            entries_written: 0,
        }
    }
}
