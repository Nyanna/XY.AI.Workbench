use crate::b::advice_target::AdviceTarget;
use crate::g::index_residency::IndexResidency;
use crate::e::index_slot::IndexSlot;
use crate::f::inner_index::InnerIndex;
use std::collections::HashMap;
use std::option::Option;
use std::sync::Arc;
use std::sync::Mutex;
use std::time::Duration;

impl IndexResidency {
    /// `advisor = None`: hints are no-ops. `idle_after`: idle threshold for cold marking.
    pub(crate) fn new(
        index: IndexSlot,
        advisor: Option<Arc<dyn AdviceTarget>>,
        idle_after: Duration,
    ) -> IndexResidency {
        IndexResidency {
            inner: Arc::new(InnerIndex {
                index,
                advisor,
                idle_after,
                tracked: Mutex::new(HashMap::new()),
            }),
        }
    }
}
