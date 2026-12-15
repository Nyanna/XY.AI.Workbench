use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::fixture_subengine_struct::FixtureSubengine;
use crate::g::iteration_outcome::IterationOutcome;
use crate::d::queue::Queue;
use crate::a::resource_kind::ResourceKind;
use crate::g::subengine_loop::SubengineLoop;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::test_handle::TestHandle;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::test_meta_subengine::TestMetaSubengine;
use crate::c::ticket::Ticket;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::allow_flag::allow_flag;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::build_subengine::buildSubengine;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::meta_subengine_fn::metaSubengine;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::warm_fn::warm;
use std::clone::Clone;
use std::iter::Iterator;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;
use std::thread;
use std::time::Instant;
use std::vec::Vec;
use crate::a::resource_kind::ResourceKind::Encoder;
use crate::a::resource_kind::ResourceKind::Scorer;
use std::sync::atomic::Ordering::SeqCst;
use std::thread::spawn;

#[test]
fn concurrent_workers_claim_each_entry_exactly_once() {
    let f = buildSubengine(10_000, false, true, allow_flag());
    let now = Instant::now();
    warm(&f, now);
    for i in 0..200u32 {
        f.own.push(metaSubengine(Encoder), i);
    }
    for i in 200..400u32 {
        f.shared.push(metaSubengine(Scorer), i);
    }
    let engine = Arc::new(f.engine);
    let total = Arc::new(AtomicUsize::new(0));
    let workers: Vec<_> = (0..4)
        .map(|_| {
            let engine = engine.clone();
            let total = total.clone();
            spawn(move || {
                loop {
                    let claimed = engine.run_iteration(now).claimed;
                    assert!(claimed <= 1, "an iteration executed {claimed} batches");
                    if claimed == 0 {
                        break;
                    }
                    total.fetch_add(claimed, SeqCst);
                }
            })
        })
        .collect();
    for worker in workers {
        worker.join().unwrap();
    }
    assert_eq!(total.load(Ordering::SeqCst), 400);
    let mut log = f.log.lock().clone();
    log.sort();
    assert_eq!(log, (0..400).collect::< Vec < u32 >> ());
    assert!(f.own.is_empty() && f.shared.is_empty());
}
