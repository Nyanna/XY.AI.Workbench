use crate::a::operation_kind::OperationKind;
use crate::b::exec_batch::ExecBatch;
use crate::d::ram_data::RamData;
use crate::f::step_output::StepOutput;
use crate::k::cpu_context::CpuContext;
use crate::t::cpu_op_error::cpu_op_error;
use crate::t::encode_rows::encode_rows;
use crate::t::resident_engine_types::ResidentStep;
use crate::t::resident_task_error::ResidentTaskError;
use crate::t::step_input::step_input;
use std::clone::Clone;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::time::Instant;
use std::vec::Vec;

/// Embeds the token sequences of an Embedding batch. `result[i]` belongs to `batch.tasks[i]`
/// and holds its rows in input order.
pub(crate) fn embed_batch(
    ctx: &CpuContext<'_>,
    batch: &ExecBatch<ResidentStep>,
) -> Vec<Result<RamData, ResidentTaskError>> {
    let kind = OperationKind::Embedding;
    let fail_all = |reason: String| -> Vec<Result<RamData, ResidentTaskError>> {
        batch.tasks.iter().map(|_| Err(cpu_op_error(kind, reason.clone()))).collect()
    };
    let Some(seed) = batch.tasks.first() else {
        return Vec::new();
    };
    let Some(model) = seed.step.node.operation.descriptor.params.requirements.model.clone() else {
        return fail_all("Embedding step without a model".to_string());
    };
    let Some(groups) = &batch.batches else {
        return fail_all("Embedding batch without token batches".to_string());
    };
    let dim = match ctx.encoder(&model) {
        Ok(lease) => {
            let dim = lease.handle().encoder().output_dim();
            lease.release(Instant::now());
            dim
        }
        Err(e) => return fail_all(e.to_string()),
    };
    let total: usize = batch.spans.iter().map(|span| span.rows).sum();
    let mut rows: Vec<Option<Vec<f32>>> = vec![None; total];
    let mut first_error: Option<String> = None;
    for group in groups {
        match encode_rows(ctx, &model, group, dim) {
            Ok(encoded) => {
                for (position, row) in group.positions.iter().zip(encoded) {
                    if let Some(slot) = rows.get_mut(*position as usize) {
                        *slot = Some(row);
                    }
                }
            }
            Err(e) => {
                first_error.get_or_insert(e);
            }
        }
    }
    batch
        .tasks
        .iter()
        .zip(&batch.spans)
        .map(|(task, span)| {
            let op = &task.step.node.operation;
            if op.kind() != kind {
                return Err(cpu_op_error(op.kind(), "joined an Embedding batch"));
            }
            if !matches!(
                step_input(&task.step.node.input),
                Some(StepOutput::Ram(RamData::TokenSequences(_)))
            ) {
                return Err(ResidentTaskError::Contract(
                    "Embedding expects token sequences".to_string(),
                ));
            }
            if let Some(expected) = op.descriptor.params.dimension.filter(|d| *d != dim) {
                return Err(ResidentTaskError::Contract(format!(
                    "Embedding expects dimension {expected}, the encoder yields {dim}"
                )));
            }
            let mut values = Vec::with_capacity(span.rows * dim);
            for slot in rows.get(span.first_row..span.first_row + span.rows).unwrap_or(&[]) {
                match slot {
                    Some(row) => values.extend_from_slice(row),
                    None => {
                        return Err(cpu_op_error(
                            kind,
                            first_error.clone().unwrap_or_else(|| "row was not encoded".to_string()),
                        ));
                    }
                }
            }
            if values.len() != span.rows * dim {
                return Err(cpu_op_error(kind, "rows of the task are missing in the batch"));
            }
            Ok(RamData::Floats(values))
        })
        .collect()
}
