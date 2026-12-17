use crate::a::batch::Batch;
use crate::g::chain_input::ChainInput;
use crate::k::cpu_context::CpuContext;
use crate::c::cpu_error::CpuError;
use crate::c::encoder::Encoder;
use crate::l::engine_step::EngineStep;
use crate::b::exec_batch::ExecBatch;
use crate::d::lease_resource::LeaseResource;
use crate::d::loaded_encoder::LoadedEncoder;
use crate::a::model_id::ModelId;
use crate::h::op_meta::OpMeta;
use crate::g::operation_descriptor::OperationDescriptor;
use crate::g::operation_node::OperationNode;
use crate::f::operation_params::OperationParams;
use crate::h::planned_operation::PlannedOperation;
use crate::d::ram_data::RamData;
use crate::m::resident_step::ResidentStep;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::e::resource_requirements::ResourceRequirements;
use crate::a::row_span::RowSpan;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::c::cpu_op_error::cpu_op_error;
use crate::o::embedding_outcome::embedding_outcome;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::encode_rows::encode_rows;
use crate::a::device_class::DeviceClass::Cpu;
use crate::a::operation_kind::OperationKind::Embedding;
use std::clone::Clone;
use std::iter::Iterator;
use std::ops::Fn;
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
    let kind = Embedding;
    let fail_all = |reason: String| -> Vec<Result<RamData, ResidentTaskError>> {
        batch.tasks.iter().map(|_| Err(cpu_op_error(kind, reason.clone()))).collect()
    };
    let Some(seed) = batch.tasks.first() else {
        return Vec::new();
    };
    let Some(model) = seed
        .step
        .node
        .operation
        .descriptor
        .params
        .requirements
        .model
        .clone() else {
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
            let missing = cpu_op_error(
                kind,
                first_error.clone().unwrap_or_else(|| "row was not encoded".to_string()),
            );
            embedding_outcome(task, *span, &rows, dim, Cpu, &missing)
        })
        .collect()
}
