use crate::h::expansion_control::ExpansionControl;
use crate::f::idle_notice::IdleNotice;
use crate::g::iteration_outcome::IterationOutcome;
use crate::a::resource_kind::ResourceKind;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_expansion_control_new::tests::idle_backpressure::idleBackpressure;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_expansion_control_new::tests::notice::notice;
use std::clone::Clone;

#[test]
fn underserved_is_sorted_and_without_duplicates() {
    let control = ExpansionControl::new();
    for kind in [ResourceKind::Scorer, ResourceKind::Tokenizer, ResourceKind::Encoder] {
        control
            .report_iteration(kind, &idleBackpressure(vec![notice(kind, "a"), notice(kind, "b")]));
    }
    let kinds = control.underserved();
    let mut expected = kinds.clone();
    expected.sort();
    expected.dedup();
    assert_eq!(kinds, expected);
    assert_eq!(kinds.len(), 3);
}
