use crate::h::expansion_control::ExpansionControl;
use crate::f::idle_notice::IdleNotice;
use crate::g::iteration_outcome::IterationOutcome;
use crate::a::resource_kind::ResourceKind;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_expansion_control_new::tests::idle_backpressure::idleBackpressure;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_expansion_control_new::tests::notice::notice;
use std::default::Default;
use std::string::ToString;
use crate::a::resource_kind::ResourceKind::Tokenizer;

#[test]
fn inits_and_evictions_are_ignored() {
    let control = ExpansionControl::new();
    let kind = Tokenizer;
    control.report_iteration(kind, &idleBackpressure(vec![notice(kind, "a")]));
    let outcome = IterationOutcome {
        inits_started: 3,
        evicted: vec!["a".to_string()],
        ..Default::default()
    };
    control.report_iteration(kind, &outcome);
    assert_eq!(control.notifications(kind).len(), 1);
}
