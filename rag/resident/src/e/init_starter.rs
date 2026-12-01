use crate::d::load_ticket::LoadTicket;
use std::marker::Send;
use std::marker::Sync;
use std::ops::Fn;
use std::sync::Arc;

/// Receives the ticket when this iteration won the lazy init. It must run the ticket
/// without blocking the loop. Dropping the ticket unrun returns the resource to
/// Uninitialized.
pub(crate) type InitStarter<H> = Arc<dyn Fn(LoadTicket<H>) + Send + Sync>;
