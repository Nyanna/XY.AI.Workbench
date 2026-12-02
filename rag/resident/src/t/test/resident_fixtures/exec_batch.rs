use crate::a::batch_config::BatchConfig;
use crate::a::row_span::RowSpan;
use crate::b::batch_payload::BatchPayload;
use crate::b::build_batches::build_batches;
use crate::b::exec_batch::ExecBatch;
use crate::t::resident_engine_types::ResidentStep;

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
