use crate::c::notification_topology::NotificationTopology;
use crate::b::subengine_notifier::SubengineNotifier;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::counter_fn::counter;
use std::sync::atomic::Ordering;

#[test]
fn each_event_wakes_once() {
    let (count, wake) = counter();
    let topo = NotificationTopology::new(2, wake);
    let n = topo.notifier(1).unwrap();
    n.notify_result();
    assert_eq!(count.load(Ordering::SeqCst), 1);
    n.notify_init_done();
    assert_eq!(count.load(Ordering::SeqCst), 2);
    n.notify_eviction_timer();
    assert_eq!(count.load(Ordering::SeqCst), 3);
    topo.notify_push();
    assert_eq!(count.load(Ordering::SeqCst), 4);
}
