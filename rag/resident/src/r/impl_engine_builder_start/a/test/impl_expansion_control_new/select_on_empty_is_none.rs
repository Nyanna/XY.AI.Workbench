use crate::k::impl_expansion_control_select::a::candidate_backpressure::CandidateBackpressure;
use crate::h::expansion_control::ExpansionControl;
use std::option::Option::None;

#[test]
fn select_on_empty_is_none() {
    let control = ExpansionControl::new();
    assert_eq!(control.select::< u32 > (& []), None);
}
