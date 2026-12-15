use crate::h::expansion_control::ExpansionControl;
use crate::f::idle_notice::IdleNotice;
use crate::g::iteration_outcome::IterationOutcome;
use crate::a::resource_kind::ResourceKind;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_expansion_control_new::tests::idle_backpressure::idleBackpressure;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_expansion_control_new::tests::notice::notice;
use std::clone::Clone;
use crate::a::resource_kind::ResourceKind::Encoder;
use crate::a::resource_kind::ResourceKind::Scorer;
use crate::a::resource_kind::ResourceKind::Tokenizer;

#[test]
fn underserved_is_sorted_and_without_duplicates() {
    let control = ExpansionControl::new();
    for kind in [Scorer, Tokenizer, Encoder] {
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
