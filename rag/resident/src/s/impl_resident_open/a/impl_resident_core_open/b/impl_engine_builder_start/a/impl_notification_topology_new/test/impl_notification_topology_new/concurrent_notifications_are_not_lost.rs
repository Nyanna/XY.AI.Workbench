use crate::c::notification_topology::NotificationTopology;
use crate::b::subengine_notifier::SubengineNotifier;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::counter_fn::counter;
use std::clone::Clone;
use std::iter::Iterator;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::vec::Vec;

#[test]
fn concurrent_notifications_are_not_lost() {
    let (count, wake) = counter();
    let topo = Arc::new(NotificationTopology::new(4, wake));
    let handles: Vec<_> = (0..4)
        .map(|i| {
            let topo = Arc::clone(&topo);
            std::thread::spawn(move || {
                let n = topo.notifier(i).unwrap();
                for _ in 0..100 {
                    n.notify_result();
                    topo.notify_push();
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    assert_eq!(count.load(Ordering::SeqCst), 800);
}
