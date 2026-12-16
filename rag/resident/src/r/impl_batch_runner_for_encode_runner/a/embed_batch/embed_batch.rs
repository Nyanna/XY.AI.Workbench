use crate::a::access_error::AccessError;
use crate::c::access_region::AccessRegion;
use crate::a::batch::Batch;
use crate::g::chain_input::ChainInput;
use crate::k::cpu_context::CpuContext;
use crate::c::cpu_error::CpuError;
use crate::a::d_type_d::DTypeD;
use crate::c::encoder::Encoder;
use crate::l::engine_step::EngineStep;
use crate::b::exec_batch::ExecBatch;
use crate::a::host_buffer::HostBuffer;
use crate::b::layout_layout::LayoutLayout;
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
use crate::d::tensor_ref::TensorRef;
use crate::b::tensor_ref_error::TensorRefError;
use crate::c::cpu_op_error::cpu_op_error;
use crate::o::embedding_outcome::embedding_outcome;
use crate::a::device_class::DeviceClass::Cpu;
use crate::a::operation_kind::OperationKind::Embedding;
use half::f16;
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
use std::sync::Arc;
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

/// Encodes one padded batch; `result[i]` is the pooled, normalized row of batch row `i`.
pub(crate) fn encode_rows(
    ctx: &CpuContext<'_>,
    model: &ModelId,
    batch: &Batch,
    dim: usize,
) -> Result<Vec<Vec<f32>>, String> {
    if dim == 0 {
        return Err("encoder output dimension is 0".to_string());
    }
    let bytes: Vec<u8> = batch
        .input_ids
        .iter()
        .chain(&batch.attention_mask)
        .flat_map(|v| v.to_le_bytes())
        .collect();
    let input = host_tensor(bytes, &[2, batch.rows, batch.seq_len], DTypeD::U32)?;
    let width = dim * 2;
    let output = host_tensor(vec![0; batch.rows * width], &[batch.rows, dim], DTypeD::F16)?;
    ctx.encode(model, &input, &output, batch.rows, batch.seq_len).map_err(|e| e.to_string())?;
    let mut raw = vec![0u8; batch.rows * width];
    output
        .region()
        .read(output.offset_bytes(), &mut raw)
        .map_err(|e| format!("reading the encoder output: {e:?}"))?;
    Ok(raw
        .chunks_exact(width)
        .map(|row| {
            row.chunks_exact(2).map(|c| f16::from_le_bytes([c[0], c[1]]).to_f32()).collect()
        })
        .collect())
}

/// Contiguous host tensor over `bytes`.
pub(crate) fn host_tensor(bytes: Vec<u8>, shape: &[usize], dtype: DTypeD) -> Result<TensorRef, String> {
    let layout = LayoutLayout::contiguous(shape, dtype);
    TensorRef::new(AccessRegion::new(Arc::new(HostBuffer::new(bytes))), layout)
        .map_err(|e| format!("host tensor {shape:?}: {e:?}"))
}
