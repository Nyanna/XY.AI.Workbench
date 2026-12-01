use crate::d::lease_resource::LeaseResource;
use crate::d::load_ticket::LoadTicket;
use std::time::Instant;

pub(crate) enum InitRequest<H> {
    /// Resource is Ready. The lease marks it as in use.
    Ready(LeaseResource<H>),
    /// This caller won the transition into Loading and must run the ticket.
    Started(LoadTicket<H>),
    /// Another caller is already loading.
    Loading,
    /// In Backoff; retry is allowed at `until`.
    Backoff { until: Instant },
    /// Not registered or disabled.
    Unavailable,
}
