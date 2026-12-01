use crate::c::notification_topology::NotificationTopology;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::counter_fn::counter;
use std::sync::atomic::Ordering;

#[test]
fn zero_subengines_still_wakes_on_push() {
    let (count, wake) = counter();
    let topo = NotificationTopology::new(0, wake);
    assert_eq!(topo.len(), 0);
    assert!(topo.is_empty());
    topo.notify_push();
    assert_eq!(count.load(Ordering::SeqCst), 1);
}
