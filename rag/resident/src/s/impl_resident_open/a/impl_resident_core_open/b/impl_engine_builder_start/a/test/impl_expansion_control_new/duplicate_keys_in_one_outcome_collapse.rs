use crate::h::expansion_control::ExpansionControl;
use crate::f::idle_notice::IdleNotice;
use crate::g::iteration_outcome::IterationOutcome;
use crate::a::resource_kind::ResourceKind;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_expansion_control_new::tests::idle_backpressure::idleBackpressure;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_expansion_control_new::tests::notice::notice;
use crate::a::resource_kind::ResourceKind::Index;

#[test]
fn duplicate_keys_in_one_outcome_collapse() {
    let control = ExpansionControl::new();
    let kind = Index;
    control.report_iteration(kind, &idleBackpressure(vec![notice(kind, "a"), notice(kind, "a")]));
    assert_eq!(control.notifications(kind).len(), 1);
}
