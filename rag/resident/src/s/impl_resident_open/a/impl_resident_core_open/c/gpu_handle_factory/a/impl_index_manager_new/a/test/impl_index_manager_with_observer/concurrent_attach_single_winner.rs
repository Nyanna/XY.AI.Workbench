use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::impl_index_manager_new::a::impl_index_manager_with_observer::tests::fake_index_manager::FakeIndexManager;
use crate::f::index_manager::IndexManager;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::impl_index_manager_new::a::impl_index_manager_with_observer::tests::manager_manager::managerManager;
use std::clone::Clone;
use std::iter::Iterator;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;
use std::thread;
use std::vec::Vec;
use std::sync::atomic::Ordering::SeqCst;
use std::thread::spawn;

#[test]
fn concurrent_attach_single_winner() {
    let m = Arc::new(managerManager());
    let wins = Arc::new(AtomicUsize::new(0));
    let handles: Vec<_> = (0..8)
        .map(|_| {
            let (m, wins) = (Arc::clone(&m), Arc::clone(&wins));
            spawn(move || {
                if m.attach(FakeIndexManager::arc(1)) {
                    wins.fetch_add(1, SeqCst);
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    assert_eq!(wins.load(Ordering::SeqCst), 1);
}
