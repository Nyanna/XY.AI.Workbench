use crate::a::abandoned::ABANDONED;
use crate::b::item::Item;
use crate::a::pending_queue::PENDINGQueue;
use crate::a::running::RUNNING;
use crate::d::impl_ticket_take_result::a::result_error_queue::ResultErrorQueue;
use crate::c::ticket::Ticket;
use crate::d::impl_ticket_take_result::a::result_error_queue::ResultErrorQueue::Abandoned;
use crate::d::impl_ticket_take_result::a::result_error_queue::ResultErrorQueue::NotReady;
use crate::d::impl_ticket_take_result::a::result_error_queue::ResultErrorQueue::Taken;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::atomic::Ordering::SeqCst;

impl<M, P, R, E> Ticket<M, P, R, E> {
    /// Move the result out (once).
    pub(crate) fn take_result(&self) -> Result<Result<R, E>, ResultErrorQueue> {
        match self.item.state() {
            PENDINGQueue | RUNNING => Err(NotReady),
            ABANDONED => Err(Abandoned),
            _ => {
                if self.item.result_taken.swap(true, SeqCst) {
                    return Err(Taken);
                }
                match unsafe { (*self.item.result.get()).take() } {
                    Some(result) => Ok(result),
                    None => Err(Taken),
                }
            }
        }
    }
}
