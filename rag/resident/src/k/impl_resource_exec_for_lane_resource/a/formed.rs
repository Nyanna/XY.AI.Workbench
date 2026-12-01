use crate::d::claim_of::ClaimOf;
use crate::b::exec_batch::ExecBatch;
use std::vec::Vec;

pub(crate) struct Formed<M, P> {
    pub(crate) batch: ExecBatch<P>,
    pub(crate) claims: Vec<ClaimOf<M, P>>,
    pub(crate) entries: usize,
}
