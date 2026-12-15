use crate::a::epoch::Epoch;
use crate::i::impl_table_publisher_run_gap::a::gap_report_consistency::GapReportConsistency;
use crate::h::table_publisher::TablePublisher;
use crate::g::table_swap::TableSwap;
use crate::a::lock::lock;
use std::ops::DerefMut;
use std::ops::FnOnce;
use std::mem::take;

impl TablePublisher {
    pub(crate) fn run_gap(&self) -> GapReportConsistency {
        let _gap = lock(&self.gap_lock);
        let drained = take(&mut *lock(&self.pending));
        let mappings_applied = drained.len();
        for (epoch, mapping) in drained {
            mapping(epoch);
        }
        let reclaimed = self.swap.reclaim(Epoch::MAX);
        GapReportConsistency {
            mappings_applied,
            reclaimed,
        }
    }
}
