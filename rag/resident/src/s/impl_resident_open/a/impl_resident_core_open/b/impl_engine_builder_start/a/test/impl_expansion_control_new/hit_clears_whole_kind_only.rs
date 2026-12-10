use crate::h::expansion_control::ExpansionControl;
use crate::f::idle_notice::IdleNotice;
use crate::g::iteration_outcome::IterationOutcome;
use crate::a::resource_kind::ResourceKind;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_expansion_control_new::tests::hit_backpressure::hitBackpressure;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_expansion_control_new::tests::idle_backpressure::idleBackpressure;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_expansion_control_new::tests::notice::notice;

#[test]
fn hit_clears_whole_kind_only() {
    let control = ExpansionControl::new();
    let (t, s) = (ResourceKind::Tokenizer, ResourceKind::Scorer);
    control.report_iteration(t, &idleBackpressure(vec![notice(t, "a"), notice(t, "b")]));
    control.report_iteration(s, &idleBackpressure(vec![notice(s, "c")]));
    let mut outcome = hitBackpressure();
    outcome.idle = vec![notice(t, "ignored")];
    control.report_iteration(t, &outcome);
    assert!(control.notifications(t).is_empty());
    assert_eq!(control.underserved(), vec![s]);
}
