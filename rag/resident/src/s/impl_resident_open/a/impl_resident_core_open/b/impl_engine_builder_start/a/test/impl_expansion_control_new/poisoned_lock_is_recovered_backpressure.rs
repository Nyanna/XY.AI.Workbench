use crate::k::impl_expansion_control_select::a::candidate_backpressure::CandidateBackpressure;
use crate::h::expansion_control::ExpansionControl;
use crate::f::idle_notice::IdleNotice;
use crate::g::iteration_outcome::IterationOutcome;
use crate::a::resource_kind::ResourceKind;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_expansion_control_new::tests::cand_backpressure::candBackpressure;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_expansion_control_new::tests::idle_backpressure::idleBackpressure;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_expansion_control_new::tests::notice::notice;
use std::clone::Clone;
use std::option::Option::None;
use std::option::Option::Some;
use std::sync::Arc;
use std::thread;
use crate::a::resource_kind::ResourceKind::Tokenizer;
use std::thread::spawn;

#[test]
fn poisoned_lock_is_recoveredBackpressure() {
    let control = Arc::new(ExpansionControl::new());
    let kind = Tokenizer;
    control.report_iteration(kind, &idleBackpressure(vec![notice(kind, "a")]));
    let poisoner = Arc::clone(&control);
    let _ = spawn(move || {
            let _guard = poisoner.state.lock().unwrap();
            panic!("poison");
        })
        .join();
    assert!(control.state.is_poisoned());
    assert_eq!(control.notifications(kind).len(), 1);
    control.mark_busy(kind, "a");
    assert!(! control.has_idle());
    assert_eq!(control.select(& [candBackpressure(0, None)]), Some(0));
}
