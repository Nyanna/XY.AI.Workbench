use crate::h::expansion_control::ExpansionControl;
use crate::f::idle_notice::IdleNotice;
use crate::g::iteration_outcome::IterationOutcome;
use crate::a::resource_kind::ResourceKind;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_expansion_control_new::tests::idle_backpressure::idleBackpressure;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_expansion_control_new::tests::notice::notice;
use crate::a::resource_kind::ResourceKind::Scorer;
use crate::a::resource_kind::ResourceKind::Tokenizer;

#[test]
fn idle_iteration_inserts_under_reported_kind() {
    let control = ExpansionControl::new();
    let foreign = notice(Scorer, "a");
    control.report_iteration(Tokenizer, &idleBackpressure(vec![foreign]));
    assert_eq!(control.notifications(ResourceKind::Tokenizer).len(), 1);
    assert!(control.notifications(ResourceKind::Scorer).is_empty());
    assert_eq!(control.underserved(), vec![ResourceKind::Tokenizer]);
    assert!(control.has_idle());
}
