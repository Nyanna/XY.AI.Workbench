#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::impl_index_manager_new::impl_index_manager_new::tests::entries_const::ENTRIES;
use crate::a::ensure_summary::EnsureSummary;
use crate::a::entry_id::EntryId;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::impl_index_manager_new::impl_index_manager_new::tests::mock_backend_residency::MockBackendResidency;
use crate::a::reconcile_summary::ReconcileSummary;
use crate::e::residency_backend::ResidencyBackend;
use crate::d::scope::Scope;
use crate::a::lock::lock;
use std::clone::Clone;
use std::default::Default;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::sync::atomic::Ordering;

impl ResidencyBackend for MockBackendResidency {
    fn ensure(&self, _scope: &Scope) -> Result<EnsureSummary, String> {
        self.ensure_calls.fetch_add(1, Ordering::SeqCst);
        if self.panic_in_ensure.swap(false, Ordering::SeqCst) {
            panic!("backend ensure panic");
        }
        if let Some((entered, release)) = lock(&self.block).take() {
            entered.send(()).unwrap();
            release.recv().unwrap();
        }
        if self.fail_ensure.load(Ordering::SeqCst) {
            return Err("ensure failed".to_string());
        }
        let mut resident = lock(&self.resident);
        let mut summary = EnsureSummary::default();
        for e in ENTRIES {
            if resident.insert(e) {
                summary.loaded += 1;
            } else {
                summary.already_resident += 1;
            }
        }
        Ok(summary)
    }

    fn is_resident(&self, entry: EntryId) -> bool {
        lock(&self.resident).contains(&entry.0)
    }

    fn pending(&self) -> bool {
        self.pending.load(Ordering::SeqCst)
    }

    fn reconcile(&self) -> Result<Option<ReconcileSummary>, String> {
        self.reconcile_calls.fetch_add(1, Ordering::SeqCst);
        lock(&self.reconcile_result)
            .clone()
            .unwrap_or(Ok(Some(ReconcileSummary::default())))
    }

    fn run_gap(&self) -> usize {
        self.gap_units.load(Ordering::SeqCst)
    }

    fn shutdown(&self) -> Result<usize, String> {
        self.shutdown_calls.fetch_add(1, Ordering::SeqCst);
        if self.fail_shutdown.load(Ordering::SeqCst) {
            return Err("shutdown failed".to_string());
        }
        Ok(self.shutdown_count.load(Ordering::SeqCst))
    }
}
