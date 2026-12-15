use crate::h::expansion_control::ExpansionControl;
use crate::f::idle_notice::IdleNotice;
use crate::g::iteration_outcome::IterationOutcome;
use crate::a::resource_kind::ResourceKind;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_expansion_control_new::tests::idle_backpressure::idleBackpressure;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_expansion_control_new::tests::notice::notice;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_expansion_control_new::tests::sorted_keys::sorted_keys;
use std::default::Default;
use crate::a::resource_kind::ResourceKind::Tokenizer;

#[test]
fn empty_idle_without_hit_changes_nothing() {
    let control = ExpansionControl::new();
    let kind = Tokenizer;
    control.report_iteration(kind, &idleBackpressure(vec![notice(kind, "a")]));
    control.report_iteration(kind, &IterationOutcome::default());
    assert_eq!(sorted_keys(control.snapshot()), vec!["a"]);
    let fresh = ExpansionControl::new();
    fresh.report_iteration(kind, &IterationOutcome::default());
    assert!(! fresh.has_idle());
}
