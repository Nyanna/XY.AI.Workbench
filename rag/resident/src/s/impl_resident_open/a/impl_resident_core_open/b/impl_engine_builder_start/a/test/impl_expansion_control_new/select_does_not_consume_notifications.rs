use crate::k::impl_expansion_control_select::a::candidate_backpressure::CandidateBackpressure;
use crate::h::expansion_control::ExpansionControl;
use crate::f::idle_notice::IdleNotice;
use crate::g::iteration_outcome::IterationOutcome;
use crate::a::resource_kind::ResourceKind;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_expansion_control_new::tests::cand_backpressure::candBackpressure;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_expansion_control_new::tests::idle_backpressure::idleBackpressure;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_expansion_control_new::tests::notice::notice;
use std::option::Option::None;
use std::option::Option::Some;
use crate::a::resource_kind::ResourceKind::Scorer;

#[test]
fn select_does_not_consume_notifications() {
    let control = ExpansionControl::new();
    let s = Scorer;
    control.report_iteration(s, &idleBackpressure(vec![notice(s, "a")]));
    let candidates = [candBackpressure(0, None), candBackpressure(1, Some(s))];
    for _ in 0..3 {
        assert_eq!(control.select(& candidates), Some(1));
    }
    assert_eq!(control.notifications(s).len(), 1);
}
