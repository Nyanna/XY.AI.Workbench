use crate::h::expansion_control::ExpansionControl;
use crate::f::idle_notice::IdleNotice;
use crate::g::iteration_outcome::IterationOutcome;
use crate::b::load_report::LoadReport;
use crate::a::resource_kind::ResourceKind;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_expansion_control_new::tests::idle_backpressure::idleBackpressure;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_expansion_control_new::tests::load_backpressure::loadBackpressure;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_expansion_control_new::tests::notice::notice;
use crate::a::resource_kind::ResourceKind::Encoder;
use crate::a::resource_kind::ResourceKind::Scorer;
use crate::a::resource_kind::ResourceKind::Tokenizer;

#[test]
fn zero_capacity_load_clears_kind_and_positive_capacity_is_inert() {
    let control = ExpansionControl::new();
    let (t, s) = (Tokenizer, Scorer);
    control.report_iteration(t, &idleBackpressure(vec![notice(t, "a")]));
    control.report_iteration(s, &idleBackpressure(vec![notice(s, "b")]));
    control.observe_load(&loadBackpressure(t, 4));
    control.observe_load(&loadBackpressure(Encoder, 4));
    assert_eq!(control.snapshot().len(), 2);
    assert!(control.notifications(ResourceKind::Encoder).is_empty());
    control.observe_load(&loadBackpressure(t, 0));
    assert_eq!(control.underserved(), vec![s]);
    control.observe_load(&loadBackpressure(Encoder, 0));
    assert_eq!(control.underserved(), vec![s]);
}
