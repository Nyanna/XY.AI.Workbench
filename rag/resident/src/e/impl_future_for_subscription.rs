use crate::b::inner_completion::InnerCompletion;
use crate::c::shared_completion::SharedCompletion;
use crate::a::slot_completion::SlotCompletion;
use crate::d::subscription::Subscription;
use futures::Future;
use std::clone::Clone;
use std::option::Option::None;
use std::option::Option::Some;
use std::pin::Pin;
use std::task::Context;
use std::task::Poll;
use std::task::Poll::Pending;
use std::task::Poll::Ready;

impl Future for Subscription {
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        let mut inner = self.shared.lock();
        match inner.slots.get_mut(&self.id) {
            None => Ready(()),
            Some(slot) if slot.notified => Ready(()),
            Some(slot) => {
                match &slot.waker {
                    Some(existing) if existing.will_wake(cx.waker()) => {}
                    _ => slot.waker = Some(cx.waker().clone()),
                }
                Pending
            }
        }
    }
}
