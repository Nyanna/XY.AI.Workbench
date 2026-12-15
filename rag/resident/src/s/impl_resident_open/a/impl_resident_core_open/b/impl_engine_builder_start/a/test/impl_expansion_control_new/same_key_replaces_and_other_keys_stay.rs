use crate::a::execution_environment::ExecutionEnvironment;
use crate::h::expansion_control::ExpansionControl;
use crate::f::idle_notice::IdleNotice;
use crate::g::iteration_outcome::IterationOutcome;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_expansion_control_new::tests::idle_backpressure::idleBackpressure;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_expansion_control_new::tests::notice::notice;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_expansion_control_new::tests::sorted_keys::sorted_keys;
use std::clone::Clone;
use crate::a::execution_environment::ExecutionEnvironment::GpuOnly;
use crate::a::resource_kind::ResourceKind::Encoder;

#[test]
fn same_key_replaces_and_other_keys_stay() {
    let control = ExpansionControl::new();
    let kind = Encoder;
    control.report_iteration(kind, &idleBackpressure(vec![notice(kind, "a"), notice(kind, "b")]));
    let mut replacement = notice(kind, "a");
    replacement.requirements = ResourceRequirements::new(
        kind,
        GpuOnly,
    );
    control.report_iteration(kind, &idleBackpressure(vec![replacement.clone()]));
    let notices = control.notifications(kind);
    assert_eq!(sorted_keys(notices.clone()), vec!["a", "b"]);
    assert!(notices.contains(& replacement));
}
