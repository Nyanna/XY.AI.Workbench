use crate::k::impl_expansion_control_select::a::candidate_backpressure::CandidateBackpressure;
use crate::h::expansion_control::ExpansionControl;
use crate::a::resource_kind::ResourceKind;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_expansion_control_new::tests::cand_backpressure::candBackpressure;
use std::option::Option::None;
use std::option::Option::Some;
use crate::a::resource_kind::ResourceKind::Scorer;

#[test]
fn select_without_notifications_takes_oldest() {
    let control = ExpansionControl::new();
    let candidates = [candBackpressure(0, Some(Scorer)), candBackpressure(1, None)];
    assert_eq!(control.select(& candidates), Some(0));
}
