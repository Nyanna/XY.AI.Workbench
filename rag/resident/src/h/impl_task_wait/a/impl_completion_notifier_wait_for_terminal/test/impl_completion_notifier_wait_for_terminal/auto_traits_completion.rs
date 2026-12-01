use crate::d::completion_notifier::CompletionNotifier;
use crate::d::subscription::Subscription;
use std::marker::Send;
use std::marker::Sync;
use std::marker::Unpin;
use std::option::Option::Some;

#[test]
fn auto_traitsCompletion() {
    fn send_sync<T: Send + Sync + Unpin>() {}
    fn is_send<T: Send>(_: &T) {}
    send_sync::<CompletionNotifier>();
    send_sync::<Subscription>();
    let n = CompletionNotifier::new();
    is_send(&n.wait_for_terminal(|| Some(1u8)));
}
