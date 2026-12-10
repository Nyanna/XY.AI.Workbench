use crate::c::notification_topology::NotificationTopology;
use crate::b::subengine_notifier::SubengineNotifier;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::counter_fn::counter;

#[test]
fn creates_requested_handles() {
    let (_, wake) = counter();
    let topo = NotificationTopology::new(3, wake);
    assert_eq!(topo.len(), 3);
    assert!(topo.notifier(2).is_some());
    assert!(topo.notifier(3).is_none());
}
