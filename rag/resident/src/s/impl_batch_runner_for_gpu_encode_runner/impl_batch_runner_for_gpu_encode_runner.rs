use crate::a::batch::Batch;
use crate::f::batch_runner::BatchRunner;
use crate::g::chain_input::ChainInput;
use crate::a::d_type::DTypeD;
use crate::a::device_class::DeviceClass;
use crate::e::device_result::DeviceResult;
use crate::c::encoder::Encoder;
use crate::l::engine_step::EngineStep;
use crate::b::event_error::EventError;
use crate::b::exec_batch::ExecBatch;
use crate::q::gpu_encode_runner::GpuEncodeRunner;
use crate::f::gpu_error::GpuError;
use crate::p::gpu_subengine::GpuSubengine;
use crate::h::gpu_workspace::GpuWorkspace;
use crate::e::init_request::InitRequest;
use crate::e::lane::Lane;
use crate::a::launch::Launch;
use crate::d::lease_resource::LeaseResource;
use crate::a::lib_tensor::LibTensor;
use crate::d::load_ticket::LoadTicket;
use crate::d::loaded_encoder::LoadedEncoder;
use crate::a::model_id::ModelId;
use crate::h::op_meta::OpMeta;
use crate::e::operation_config::OperationConfig;
use crate::a::operation_kind::OperationKind;
use crate::g::operation_node::OperationNode;
use crate::e::pending_encode::PendingEncode;
use crate::h::planned_operation::PlannedOperation;
use crate::b::pool_norm::PoolNorm;
use crate::a::projection::Projection;
use crate::d::ram_data::RamData;
use crate::b::region_handle::RegionHandle;
use crate::m::resident_step::ResidentStep;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::a::row_span::RowSpan;
use crate::c::staged_outputs::StagedOutputs;
use crate::n::step_closer::StepCloser;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::a::task_id::TaskId;
use crate::a::transformer_error::TransformerError;
use crate::b::transformer_model::TransformerModel;
use crate::s::impl_batch_runner_for_gpu_encode_runner::b::device_rows_step::device_rows_step::device_rows_step;
use crate::n::embedding_contract::embedding_contract;
use crate::o::embedding_outcome::embedding_outcome;
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::gpu_encoder_for::gpu_encoder_for;
use crate::b::lib_tensor_device_addr::lib_tensor_device_addr;
use crate::a::lock::lock;
use crate::c::op_error::op_error;
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::order_after_candle::order_after_candle;
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::ordered_rows::ordered_rows;
use crate::a::panic_reason::panic_reason;
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::pool_on_device::pool_on_device;
use candle_core::Device;
use cudarc::driver::result as drv;
use cudarc::driver::result;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::convert::AsRef;
use std::convert::Into;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::mem::drop;
use std::ops::Fn;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::panic::AssertUnwindSafe;
use std::panic::catch_unwind;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::time::Instant;
use std::vec::Vec;
use candle_core::Device::Cuda;
use crate::a::launch::Launch::Finished;
use crate::a::launch::Launch::Pending;
use crate::a::operation_kind::OperationKind::Embedding;
use crate::e::init_request::InitRequest::Backoff;
use crate::e::init_request::InitRequest::Loading;
use crate::e::init_request::InitRequest::Ready;
use crate::e::init_request::InitRequest::Started;
use crate::e::init_request::InitRequest::Unavailable;
use crate::f::step_output::StepOutput::Ram;
use cudarc::driver::result::memcpy_dtod_async;
use std::mem::size_of;
use std::mem::take;

impl BatchRunner<ResidentStep> for GpuEncodeRunner {
    fn collect(
        &self,
        _lane: &mut Lane,
        batch: ExecBatch<ResidentStep>,
        result: Result<(), EventError>,
    ) {
        let ExecBatch { tasks, spans, .. } = batch;
        let Some(key) = tasks.first().map(|step| step.step.node.task_id) else {
            return;
        };
        let device = self.closer.device;
        let workspace = self.workspace.as_deref();
        let fail = |reason: String| op_error(device, Embedding, reason);
        let release = |staged: &StagedOutputs| {
            if let Some(workspace) = workspace {
                for handle in staged.regions.iter().flatten() {
                    workspace.release(*handle);
                }
            }
        };
        let pending = lock(&self.pending).remove(&key);
        let outcomes: Vec<Result<StepOutput, ResidentTaskError>> = match (
            pending,
            result,
        ) {
            (None, _) => {
                tasks
                    .iter()
                    .map(|_| Err(fail("the batch was not launched".into())))
                    .collect()
            }
            (Some(pending), Err(e)) => {
                release(&pending.staged);
                pending.lease.release(Instant::now());
                tasks.iter().map(|_| Err(fail(e.cause.clone()))).collect()
            }
            (Some(pending), Ok(())) => {
                let total = spans.iter().map(|span| span.rows).sum();
                let dim = pending.lease.handle.encoder.pool_norm.dim;
                let rows = if pending.staged.regions.iter().any(Option::is_none) {
                    catch_unwind(AssertUnwindSafe(|| pooled_rows(&pending, total)))
                        .unwrap_or_else(|payload| Err(panic_reason(payload.as_ref())))
                } else {
                    Ok(Vec::new())
                };
                let PendingEncode { lease, staged, .. } = pending;
                lease.release(Instant::now());
                let missing = fail("row was not encoded".into());
                tasks
                    .iter()
                    .zip(&spans)
                    .zip(staged.regions)
                    .map(|((step, span), region)| match (region, workspace) {
                        (Some(handle), Some(workspace)) => {
                            device_embedding_outcome(
                                step,
                                *span,
                                handle,
                                dim,
                                device,
                                workspace,
                            )
                        }
                        (Some(_), None) => {
                            Err(fail("a staged output has no workspace".into()))
                        }
                        (None, _) => {
                            match &rows {
                                Ok(rows) => {
                                    embedding_outcome(step, *span, rows, dim, device, &missing)
                                        .map(Ram)
                                }
                                Err(reason) => Err(fail(reason.clone())),
                            }
                        }
                    })
                    .collect()
            }
        };
        for (mut step, outcome) in tasks.into_iter().zip(outcomes) {
            self.closer.close_output(&mut step, outcome);
        }
    }

    fn discard(&self, batch: &ExecBatch<ResidentStep>) {
        let Some(key) = batch.tasks.first().map(|step| step.step.node.task_id) else {
            return
        };
        if let Some(pending) = lock(&self.pending).remove(&key) {
            if let Some(workspace) = self.workspace.as_deref() {
                for handle in pending.staged.regions.iter().flatten() {
                    workspace.release(*handle);
                }
            }
            pending.lease.release(Instant::now());
        }
    }

    fn run(&self, lane: &mut Lane, batch: &mut ExecBatch<ResidentStep>) -> Launch {
        let Some(seed) = batch.tasks.first() else {
            return Finished;
        };
        if seed.step.node.operation.kind() != Embedding {
            let steps = take(&mut batch.tasks);
            let workspace = self.workspace.as_deref();
            self.closer
                .run_each_output(
                    steps,
                    |step| device_rows_step(step, self.dimension, workspace),
                );
            return Finished;
        }
        let key = seed.step.node.task_id;
        let view: &ExecBatch<ResidentStep> = batch;
        let launched = catch_unwind(AssertUnwindSafe(|| launch_encode(self, lane, view)))
            .unwrap_or_else(|payload| Err(panic_reason(payload.as_ref())));
        match launched {
            Ok(pending) => {
                lock(&self.pending).insert(key, pending);
                Pending
            }
            Err(reason) => {
                let error = op_error(
                    self.closer.device,
                    Embedding,
                    reason,
                );
                for mut step in take(&mut batch.tasks) {
                    self.closer.close(&mut step, Err(error.clone()));
                }
                Finished
            }
        }
    }
}

/// Enqueues the copy of `rows` rows of the contiguous F32 `[n, dim]` tensor, starting at row
/// `first`, to the device address `dst` on the tensor's stream.
fn copy_rows_to_device(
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

/// Device output of one Embedding step whose rows were staged in `handle`; the region is
/// released if the step cannot take it.
fn device_embedding_outcome(
    step: &ResidentStep,
    span: RowSpan,
    handle: RegionHandle,
    dim: usize,
    device: DeviceClass,
    workspace: &GpuWorkspace,
) -> Result<StepOutput, ResidentTaskError> {
    let outcome = embedding_contract(step, dim, device).and_then(|()| {
        workspace
            .device_result(handle, span.rows, dim)
            .map_err(|e| op_error(device, Embedding, e))
    });
    if outcome.is_err() {
        workspace.release(handle);
    }
    outcome.map(StepOutput::Device)
}

/// Leases the encoder of the batch without blocking, enqueues forward pass and pooling of every
/// token batch on the encoder's stream and orders `lane` behind that work.
fn launch_encode(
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

/// Host copy of the pooled rows of a completed batch; `result[p]` is concatenated row `p`.
fn pooled_rows(pending: &PendingEncode, total: usize) -> Result<Vec<Option<Vec<f32>>>, String> {
    let mut rows = vec![None; total];
    for (positions, tensor) in &pending.groups {
        let values: Vec<Vec<f32>> = tensor.tensor.to_vec2().map_err(|e| e.to_string())?;
        if values.len() != positions.len() {
            return Err(format!("{} pooled rows for {} positions", values.len(), positions.len()));
        }
        for (position, row) in positions.iter().zip(values) {
            let Some(slot) = rows.get_mut(*position as usize) else {
                return Err(format!("row position {position} is outside of {total} rows"));
            };
            *slot = Some(row);
        }
    }
    Ok(rows)
}

/// Enqueues, after the pooling of `groups`, the copy of the rows of every task that keeps its
/// output on the device into a workspace region of its own. Without a workspace every task
/// materializes.
fn stage_outputs(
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
