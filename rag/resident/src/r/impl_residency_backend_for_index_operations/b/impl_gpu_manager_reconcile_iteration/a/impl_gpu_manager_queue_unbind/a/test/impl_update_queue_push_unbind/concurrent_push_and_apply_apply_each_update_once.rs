use crate::g::address_map::AddressMap;
use crate::b::entry_ref::EntryRef;
use crate::d::residency_directory::ResidencyDirectory;
use crate::b::slot_ref::SlotRef;
use crate::a::stamp::Stamp;
use crate::d::update_queue::UpdateQueue;
use crate::c::warning::Warning;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_gpu_manager_queue_unbind::a::impl_update_queue_push_unbind::tests::eref_update::erefUpdate;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_gpu_manager_queue_unbind::a::impl_update_queue_push_unbind::tests::map_with::map_with;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_gpu_manager_queue_unbind::a::impl_update_queue_push_unbind::tests::sref::sref;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_gpu_manager_queue_unbind::a::impl_update_queue_push_unbind::tests::st_::st;
use std::clone::Clone;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::sync::Arc;
use std::thread;
use std::vec::Vec;

#[test]
fn concurrent_push_and_apply_apply_each_update_once() {
    let q = Arc::new(UpdateQueue::new());
    let dir = Arc::new(ResidencyDirectory::new());
    let map = Arc::new(map_with(&[(1, 0, 64)]));
    let mut handles = Vec::new();
    for t in 0..4u64 {
        let q = Arc::clone(&q);
        handles
            .push(
                thread::spawn(move || {
                    for i in 0..16u64 {
                        let id = t * 16 + i;
                        q.push_bind(erefUpdate(id), sref(1, id as u32), st(id));
                    }
                }),
            );
    }
    let appliers: Vec<_> = (0..2)
        .map(|_| {
            let (q, dir, map) = (Arc::clone(&q), Arc::clone(&dir), Arc::clone(&map));
            thread::spawn(move || {
                let mut total = 0;
                for _ in 0..50 {
                    total += q.apply(&dir, &map);
                }
                total
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    let mut total: usize = appliers.into_iter().map(|h| h.join().unwrap()).sum();
    total += q.apply(&dir, &map);
    assert_eq!(total, 64);
    assert_eq!(dir.len(), 64);
    assert!(q.is_empty());
    assert!(q.take_warnings().is_empty());
}
