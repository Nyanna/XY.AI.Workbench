use crate::h::expansion_control::ExpansionControl;
use crate::f::idle_notice::IdleNotice;
use crate::g::iteration_outcome::IterationOutcome;
use crate::a::resource_kind::ResourceKind;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_expansion_control_new::tests::idle_backpressure::idleBackpressure;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_expansion_control_new::tests::notice::notice;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_expansion_control_new::tests::sorted_keys::sorted_keys;
use crate::a::resource_kind::ResourceKind::Scorer;
use crate::a::resource_kind::ResourceKind::Tokenizer;

#[test]
fn mark_busy_removes_only_matching_key() {
    let control = ExpansionControl::new();
    let kind = Scorer;
    control.report_iteration(kind, &idleBackpressure(vec![notice(kind, "a"), notice(kind, "b")]));
    control.mark_busy(kind, "unknown");
    control.mark_busy(Tokenizer, "a");
    assert_eq!(control.notifications(kind).len(), 2);
    control.mark_busy(kind, "a");
    assert_eq!(sorted_keys(control.notifications(kind)), vec!["b"]);
    control.mark_busy(kind, "b");
    assert!(! control.has_idle());
    assert!(control.underserved().is_empty());
}
