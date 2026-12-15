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
use crate::a::resource_kind::ResourceKind::Tokenizer;

#[test]
fn select_falls_back_to_oldest_when_nothing_matches() {
    let control = ExpansionControl::new();
    let s = Scorer;
    control.report_iteration(s, &idleBackpressure(vec![notice(s, "a")]));
    let candidates = [candBackpressure(0, None), candBackpressure(1, Some(Tokenizer))];
    assert_eq!(control.select(& candidates), Some(0));
}
