use crate::a::batch::Batch;
use crate::a::batch_config::BatchConfig;
use crate::a::batch_error_batching::BatchErrorBatching;
use crate::b::batch_payload::BatchPayload;
use crate::l::engine_step::EngineStep;
use crate::b::exec_batch::ExecBatch;
use crate::m::resident_step::ResidentStep;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::a::row_span::RowSpan;
use crate::b::build_batches::build_batches;
use std::iter::Iterator;
use std::option::Option;
use std::vec::Vec;

/// The batch a lane resource forms from `steps`; with `pad_token_id` the rows are split into
/// token batches of a small budget, so that several batches and reordered rows occur.
pub(crate) fn exec_batch(steps: Vec<ResidentStep>, pad_token_id: Option<u32>) -> ExecBatch<ResidentStep> {
    let mut spans = Vec::new();
    let mut first_row = 0;
    for step in &steps {
        let rows = step.sequences().len();
        spans.push(RowSpan { first_row, rows });
        first_row += rows;
    }
    let batches = pad_token_id.map(|pad_token_id| {
        let sequences: Vec<Vec<u32>> =
            steps.iter().flat_map(|step| step.sequences().iter().cloned()).collect();
        let config = BatchConfig { token_budget: 32, max_seq_len: 512, pad_token_id };
        build_batches(&sequences, &config).unwrap()
    });
    ExecBatch { tasks: steps, spans, batches }
}
