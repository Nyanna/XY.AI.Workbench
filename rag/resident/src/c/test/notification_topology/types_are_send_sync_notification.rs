use crate::c::notification_topology::NotificationTopology;
use crate::b::subengine_notifier::SubengineNotifier;
#[cfg(test)]
use crate::c::notification_topology::tests::assert_send_sync_notification::assert_send_syncNotification;

#[test]
fn types_are_send_syncNotification() {
    assert_send_syncNotification::<SubengineNotifier>();
    assert_send_syncNotification::<NotificationTopology>();
}
