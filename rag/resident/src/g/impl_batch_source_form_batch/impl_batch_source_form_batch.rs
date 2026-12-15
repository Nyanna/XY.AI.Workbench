use crate::a::batch::Batch;
use crate::a::batch_config::BatchConfig;
use crate::a::batch_error_batching::BatchErrorBatching;
use crate::a::batch_key::BatchKey;
use crate::a::batch_limit::BatchLimit;
use crate::b::batch_meta::BatchMeta;
use crate::b::batch_payload::BatchPayload;
use crate::e::batch_source::BatchSource;
use crate::d::claim_of::ClaimOf;
use crate::c::claim_queue::ClaimQueue;
use crate::b::exec_batch::ExecBatch;
use crate::g::impl_batch_source_form_batch::a::fit_state::FitState;
use crate::e::formed::Formed;
use crate::f::has_resource_requirements::HasResourceRequirements;
use crate::a::row_span::RowSpan;
use crate::b::build_batches::build_batches;
use log::error;
use std::default::Default;
use std::iter::Iterator;
use std::marker::Send;
use std::marker::Sync;
use std::option::Option::None;
use std::option::Option::Some;
use std::vec::Vec;
use crate::a::batch_limit::BatchLimit::Tasks;
use crate::a::batch_limit::BatchLimit::Tokens;

impl<M, P> BatchSource<'_, M, P>
where
    P: BatchPayload,
    M: BatchMeta + HasResourceRequirements + Send + Sync + 'static, {
    /// Joins the seed with further claimable entries of the same batch key up to the limit.
    pub(crate) fn form_batch(&self, seed_claim: ClaimOf<M, P>, seed: P) -> Formed<M, P> {
        let key = seed.batch_key();
        let mut state = FitState::default();
        let seed_lens: Vec<usize> = seed.sequences().iter().map(Vec::len).collect();
        state.absorb(self.limit, &seed_lens);
        let mut payloads = vec![seed];
        let mut claims = vec![seed_claim];
        if let Some(key) = key {
            self.scan(&key, &mut state, &mut payloads, &mut claims);
        }
        let mut spans = Vec::with_capacity(payloads.len());
        let mut first_row = 0;
        for payload in &payloads {
            let rows = payload.sequences().len();
            spans.push(RowSpan { first_row, rows });
            first_row += rows;
        }
        let entries = if first_row == 0 { payloads.len() } else { first_row };
        let batches = match self.limit {
            Tokens { token_budget, max_seq_len, pad_token_id } => {
                let sequences: Vec<Vec<u32>> = payloads
                    .iter()
                    .flat_map(|p| p.sequences().iter().cloned())
                    .collect();
                let config = BatchConfig {
                    token_budget: *token_budget,
                    max_seq_len: *max_seq_len,
                    pad_token_id: *pad_token_id,
                };
                Some(
                    build_batches(&sequences, &config)
                        .unwrap_or_else(|e| {
                            error!("lane batching: build_batches failed: {e:?}");
                            Vec::new()
                        }),
                )
            }
            Tasks(_) => None,
        };
        Formed {
            batch: ExecBatch {
                tasks: payloads,
                spans,
                batches,
            },
            claims,
            entries,
        }
    }
}
