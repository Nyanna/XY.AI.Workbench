use crate::a::entry_id::EntryId;
use crate::r::impl_resident_index_tree::a::index_progress::IndexProgress;
use crate::g::index_store::IndexStore;
use crate::r::impl_resident_index_tree::b::impl_resident_index_tree_with_progress::b::ingest_batches::IngestBatches;
use crate::a::precision::Precision;
use crate::p::resident_core::resident_core::ResidentCore;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::a::task_result_kind::TaskResultKind;
use futures::stream::FuturesUnordered;
use std::collections::HashSet;
use std::default::Default;
use std::ops::FnMut;

impl<'a> IngestBatches<'a> {
    pub(crate) fn new(
        core: &'a ResidentCore,
        store: &'a IndexStore,
        precision: Precision,
        observe: &'a mut dyn FnMut(IndexProgress),
    ) -> Self {
        Self {
            core,
            store,
            precision,
            in_flight: HashSet::new(),
            pending: FuturesUnordered::new(),
            progress: IndexProgress::default(),
            observe,
        }
    }
}
