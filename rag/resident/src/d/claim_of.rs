use crate::c::claim_queue::ClaimQueue;

pub(crate) type ClaimOf<M, P> = ClaimQueue<M, P, (), ()>;
