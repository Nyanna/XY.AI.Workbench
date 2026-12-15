use crate::k::impl_expansion_control_select::a::candidate_backpressure::CandidateBackpressure;
use crate::h::expansion_control::ExpansionControl;
use crate::f::idle_notice::IdleNotice;
use crate::g::iteration_outcome::IterationOutcome;
use crate::a::resource_kind::ResourceKind;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_expansion_control_new::tests::cand_backpressure::candBackpressure;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_expansion_control_new::tests::idle_backpressure::idleBackpressure;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_expansion_control_new::tests::notice::notice;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_expansion_control_new::tests::sorted_keys::sorted_keys;
use std::clone::Clone;
use std::iter::Iterator;
use std::option::Option::Some;
use std::sync::Arc;
use std::thread;
use std::vec::Vec;
use crate::a::resource_kind::ResourceKind::Tokenizer;
use std::thread::spawn;

#[test]
fn concurrent_use_keeps_state_consistent() {
    let control = Arc::new(ExpansionControl::new());
    let kind = Tokenizer;
    let handles: Vec<_> = (0..4)
        .map(|i| {
            let control = Arc::clone(&control);
            spawn(move || {
                for n in 0..200 {
                    let key = format!("k{}", (i + n) % 5);
                    control.report_iteration(kind, &idleBackpressure(vec![notice(kind, & key)]));
                    let _ = control.select(&[candBackpressure(0, Some(kind))]);
                    if n % 7 == 0 {
                        control.mark_busy(kind, &key);
                    }
                }
            })
        })
        .collect();
    for handle in handles {
        handle.join().unwrap();
    }
    let notices = control.notifications(kind);
    let mut keys = sorted_keys(notices);
    let len = keys.len();
    keys.dedup();
    assert_eq!(keys.len(), len);
    assert!(len <= 5);
}
