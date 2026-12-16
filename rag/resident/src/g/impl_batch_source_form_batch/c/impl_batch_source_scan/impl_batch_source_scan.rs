use std::iter::once;
use crate::a::batch_key::BatchKey;
use crate::a::batch_limit::BatchLimit;
use crate::b::batch_meta::BatchMeta;
use crate::b::batch_payload::BatchPayload;
use crate::e::batch_source::BatchSource;
use crate::d::claim_of::ClaimOf;
use crate::c::claim_queue::ClaimQueue;
use crate::g::impl_batch_source_form_batch::a::fit_state::FitState;
use crate::f::has_resource_requirements::HasResourceRequirements;
use crate::d::queue::Queue;
use log::warn;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::marker::Send;
use std::marker::Sync;
use std::ops::Fn;
use std::option::Option::Some;
use std::vec::Vec;

impl<M, P> BatchSource<'_, M, P>
where
    P: BatchPayload,
    M: BatchMeta + HasResourceRequirements + Send + Sync + 'static, {
    pub(crate) fn scan(
        &self,
        key: &BatchKey,
        state: &mut FitState,
        payloads: &mut Vec<P>,
        claims: &mut Vec<ClaimOf<M, P>>,
    ) {
        for queue in once(self.own).chain(self.shared) {
            while !state.is_full(self.limit) {
                let claimed = queue
                    .take_where(|m| {
                        (self.filter)(m) && m.batch_key().as_ref() == Some(key)
                            && state.fits(self.limit, m.seq_lengths())
                    });
                let Some(mut claim) = claimed else {
                    break;
                };
                let Some(payload) = claim.take_payload() else {
                    continue;
                };
                if claim.meta().seq_lengths().len() != payload.sequences().len() {
                    warn!("lane batching: metadata row count differs from payload");
                }
                state.absorb(self.limit, claim.meta().seq_lengths());
                payloads.push(payload);
                claims.push(claim);
            }
        }
    }
}
