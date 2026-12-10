use crate::c::notification_topology::NotificationTopology;
use crate::b::subengine_notifier::SubengineNotifier;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::counter_fn::counter;
use std::sync::atomic::Ordering;

#[test]
fn iteration_wakes_only_with_progress() {
    let (count, wake) = counter();
    let topo = NotificationTopology::new(1, wake);
    let n = topo.notifier(0).unwrap();
    n.notify_iteration(false);
    assert_eq!(count.load(Ordering::SeqCst), 0);
    n.notify_iteration(true);
    assert_eq!(count.load(Ordering::SeqCst), 1);
}
