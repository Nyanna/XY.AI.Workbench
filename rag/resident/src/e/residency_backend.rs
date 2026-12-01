use crate::a::ensure_summary::EnsureSummary;
use crate::a::entry_id::EntryId;
use crate::a::reconcile_summary::ReconcileSummary;
use crate::d::scope::Scope;
use std::marker::Send;
use std::marker::Sync;
use std::option::Option;
use std::result::Result;
use std::string::String;

pub(crate) trait ResidencyBackend: Send + Sync {
    fn ensure(&self, scope: &Scope) -> Result<EnsureSummary, String>;
    /// `Ok(None)`: the index no longer exists.
    fn reconcile(&self) -> Result<Option<ReconcileSummary>, String>;
    /// Never blocks.
    fn pending(&self) -> bool;
    fn is_resident(&self, entry: EntryId) -> bool;
    /// Returns the number of completed units.
    fn run_gap(&self) -> usize;
    /// Returns the number of released segments.
    fn shutdown(&self) -> Result<usize, String>;
}
