use crate::a::ensure_summary::EnsureSummary;
use crate::b::index_spec::IndexSpec;
use crate::a::reconcile_summary::ReconcileSummary;
use crate::h::residency_controller::ResidencyController;
use crate::b::residency_error_residency::ResidencyErrorResidency;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn public_types_are_send_sync() {
    fn check<T: Send + Sync>() {}
    check::<ResidencyController>();
    check::<IndexSpec>();
    check::<EnsureSummary>();
    check::<ReconcileSummary>();
    check::<ResidencyErrorResidency>();
}
