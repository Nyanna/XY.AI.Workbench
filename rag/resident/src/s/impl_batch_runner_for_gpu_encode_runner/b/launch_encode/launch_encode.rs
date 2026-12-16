use crate::a::batch::Batch;
use crate::g::chain_input::ChainInput;
use crate::a::d_type_d::DTypeD;
use crate::c::encoder::Encoder;
use crate::l::engine_step::EngineStep;
use crate::b::exec_batch::ExecBatch;
use crate::q::gpu_encode_runner::GpuEncodeRunner;
use crate::f::gpu_error::GpuError;
use crate::p::gpu_subengine::GpuSubengine;
use crate::h::gpu_workspace::GpuWorkspace;
use crate::e::lane::Lane;
use crate::d::lease_resource::LeaseResource;
use crate::a::lib_tensor::LibTensor;
use crate::d::load_ticket::LoadTicket;
use crate::d::loaded_encoder::LoadedEncoder;
use crate::a::model_id::ModelId;
use crate::h::op_meta::OpMeta;
use crate::e::operation_config::OperationConfig;
use crate::g::operation_node::OperationNode;
use crate::e::pending_encode::PendingEncode;
use crate::h::planned_operation::PlannedOperation;
use crate::b::pool_norm::PoolNorm;
use crate::a::projection::Projection;
use crate::b::region_handle::RegionHandle;
use crate::m::resident_step::ResidentStep;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::a::row_span::RowSpan;
use crate::c::staged_outputs::StagedOutputs;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::a::task_id::TaskId;
use crate::a::transformer_error::TransformerError;
use crate::b::transformer_model::TransformerModel;
use crate::s::impl_batch_runner_for_gpu_encode_runner::b::launch_encode::a::gpu_encoder_for::gpu_encoder_for;
use crate::b::lib_tensor_device_addr::lib_tensor_device_addr;
use crate::s::impl_batch_runner_for_gpu_encode_runner::b::launch_encode::a::order_after_candle::order_after_candle;
use crate::s::impl_batch_runner_for_gpu_encode_runner::b::launch_encode::a::ordered_rows::ordered_rows;
use crate::s::impl_batch_runner_for_gpu_encode_runner::b::launch_encode::a::pool_on_device::pool_on_device;
use crate::e::init_request::InitRequest::Backoff;
use crate::e::init_request::InitRequest::Loading;
use crate::e::init_request::InitRequest::Ready;
use crate::e::init_request::InitRequest::Started;
use crate::e::init_request::InitRequest::Unavailable;
use candle_core::Device::Cuda;
use cudarc::driver::result::memcpy_dtod_async;
use std::clone::Clone;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::mem::drop;
use std::mem::size_of;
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

/// Leases the encoder of the batch without blocking, enqueues forward pass and pooling of every
/// token batch on the encoder's stream and orders `lane` behind that work.
pub(crate) fn launch_encode(
    runner: &GpuEncodeRunner,
    lane: &Lane,
    batch: &ExecBatch<ResidentStep>,
) -> Result<PendingEncode, String> {
    let seed = batch.tasks.first().ok_or_else(|| "empty batch".to_string())?;
    let groups = batch
        .batches
        .as_ref()
        .ok_or_else(|| "Embedding batch without token batches".to_string())?;
    let model = gpu_encoder_for(&runner.encoders, seed.step.node.operation.config.dtype)
        .ok_or_else(|| "no GPU encoder is registered".to_string())?;
    let request = runner
        .sub
        .request_model(model, seed.step.node.task_id.0, Instant::now())
        .map_err(|e| format!("encoder {model}: {e:?}"))?;
    let lease = match request {
        Ready(lease) => lease,
        Started(ticket) => {
            drop(ticket);
            return Err(format!("encoder {model} is not loaded"));
        }
        Loading => return Err(format!("encoder {model} is still loading")),
        Backoff { .. } => {
            return Err(format!("encoder {model} failed to load"));
        }
        Unavailable => return Err(format!("encoder {model} is unavailable")),
    };
    let encoder = &lease.handle.encoder;
    if encoder.projection.is_some() {
        return Err(format!("encoder {model}: projection layers do not run on the GPU"));
    }
    let mut pooled = Vec::with_capacity(groups.len());
    for group in groups {
        let hidden = encoder
            .model
            .forward_hidden(
                &group.input_ids,
                &group.attention_mask,
                group.rows,
                group.seq_len,
            )
            .map_err(|e| format!("encoder {model}: {e:?}"))?;
        let rows = pool_on_device(&hidden, &group.attention_mask, &encoder.pool_norm)?;
        pooled.push((group.positions.clone(), rows));
    }
    let staged = stage_outputs(
        runner.workspace.as_deref(),
        batch,
        &pooled,
        encoder.pool_norm.dim,
    )?;
    if let Err(e) = order_after_candle(&encoder.model.device, lane) {
        if let Some(workspace) = runner.workspace.as_deref() {
            for handle in staged.regions.iter().flatten() {
                workspace.release(*handle);
            }
        }
        return Err(e);
    }
    Ok(PendingEncode {
        groups: pooled,
        lease,
        staged,
    })
}

/// Enqueues the copy of `rows` rows of the contiguous F32 `[n, dim]` tensor, starting at row
/// `first`, to the device address `dst` on the tensor's stream.
pub(crate) fn copy_rows_to_device(
    tensor: &LibTensor,
    first: usize,
    rows: usize,
    dst: u64,
) -> Result<(), String> {
    let &[n, dim] = tensor.tensor.dims() else {
        return Err(format!("rows tensor has shape {:?}", tensor.tensor.dims()));
    };
    if first + rows > n {
        return Err(format!("rows {first}..{} are outside of {n} rows", first + rows));
    }
    if rows == 0 {
        return Ok(());
    }
    let Cuda(cuda) = tensor.tensor.device() else {
        return Err("the rows are not on a CUDA device".to_string());
    };
    let width = dim * size_of::<f32>();
    let src = lib_tensor_device_addr(tensor)? + (first * width) as u64;
    let stream = cuda.cuda_stream();
    stream.context().bind_to_thread().map_err(|e| e.to_string())?;
    unsafe { memcpy_dtod_async(dst, src, rows * width, stream.cu_stream()) }
        .map_err(|e| e.to_string())
}

/// Enqueues, after the pooling of `groups`, the copy of the rows of every task that keeps its
/// output on the device into a workspace region of its own. Without a workspace every task
/// materializes.
pub(crate) fn stage_outputs(
    workspace: Option<&GpuWorkspace>,
    batch: &ExecBatch<ResidentStep>,
    groups: &[(Vec<u32>, LibTensor)],
    dim: usize,
) -> Result<StagedOutputs, String> {
    let none = || StagedOutputs { regions: vec![None; batch.tasks.len()], ordered: None };
    let Some(workspace) = workspace else {
        return Ok(none());
    };
    if batch.tasks.iter().all(|step| step.step.node.materialize()) {
        return Ok(none());
    }
    let total = batch.spans.iter().map(|span| span.rows).sum();
    let ordered = ordered_rows(groups, total)?;
    let mut regions: Vec<Option<_>> = Vec::with_capacity(batch.tasks.len());
    for (step, span) in batch.tasks.iter().zip(&batch.spans) {
        if step.step.node.materialize() {
            regions.push(None);
            continue;
        }
        let staged = workspace.allocate_rows(span.rows, dim).and_then(|handle| {
            match copy_rows_to_device(&ordered, span.first_row, span.rows, workspace.base + handle.offset()) {
                Ok(()) => Ok(handle),
                Err(e) => {
                    workspace.release(handle);
                    Err(e)
                }
            }
        });
        match staged {
            Ok(handle) => regions.push(Some(handle)),
            Err(e) => {
                for handle in regions.into_iter().flatten() {
                    workspace.release(handle);
                }
                return Err(e);
            }
        }
    }
    Ok(StagedOutputs { regions, ordered: Some(ordered) })
}
