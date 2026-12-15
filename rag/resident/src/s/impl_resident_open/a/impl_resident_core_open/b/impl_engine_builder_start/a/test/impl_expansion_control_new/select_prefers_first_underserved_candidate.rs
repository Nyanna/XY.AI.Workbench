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
use crate::a::resource_kind::ResourceKind::Encoder;
use crate::a::resource_kind::ResourceKind::Scorer;
use crate::a::resource_kind::ResourceKind::Tokenizer;

#[test]
fn select_prefers_first_underserved_candidate() {
    let control = ExpansionControl::new();
    let (t, s) = (Tokenizer, Scorer);
    control.report_iteration(s, &idleBackpressure(vec![notice(s, "a")]));
    control.report_iteration(t, &idleBackpressure(vec![notice(t, "b")]));
    let candidates = [
        candBackpressure(0, Some(Encoder)),
        candBackpressure(1, None),
        candBackpressure(2, Some(s)),
        candBackpressure(3, Some(t)),
    ];
    assert_eq!(control.select(& candidates), Some(2));
    assert_eq!(control.select(& candidates), Some(2));
}
