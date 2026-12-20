use crate::a::batch::Batch;
use crate::a::calibration_status::CalibrationStatus;
use crate::g::chain_input::ChainInput;
use crate::a::d_type_d::DTypeD;
use crate::a::device_class::DeviceClass;
use crate::c::encoder::Encoder;
use crate::h::encoder_profiles::EncoderProfiles;
use crate::l::engine_step::EngineStep;
use crate::b::exec_batch::ExecBatch;
use crate::q::gpu_encode_runner::GpuEncodeRunner;
use crate::p::gpu_subengine::GpuSubengine;
use crate::h::gpu_workspace::GpuWorkspace;
use crate::e::lane::Lane;
use crate::d::lease_resource::LeaseResource;
use crate::a::lib_tensor::LibTensor;
use crate::d::loaded_encoder::LoadedEncoder;
use crate::a::model_id::ModelId;
use crate::h::op_meta::OpMeta;
use crate::e::operation_config::OperationConfig;
use crate::g::operation_node::OperationNode;
use crate::e::pending_encode::PendingEncode;
use crate::h::planned_operation::PlannedOperation;
use crate::a::precision::Precision;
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
use crate::b::transformer_model::TransformerModel;
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::gpu_encode_group::gpu_encode_group::gpu_encode_group;
use crate::s::impl_batch_runner_for_gpu_encode_runner::b::launch_encode::a::gpu_encoder_for::gpu_encoder_for;
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::gpu_encoder_lease::gpu_encoder_lease;
use crate::b::lib_tensor_device_addr::lib_tensor_device_addr;
use crate::s::impl_batch_runner_for_gpu_encode_runner::b::launch_encode::a::order_after_candle::order_after_candle;
use crate::s::impl_batch_runner_for_gpu_encode_runner::b::launch_encode::a::ordered_rows::ordered_rows;
use crate::a::d_type_d::DTypeD::F32;
use candle_core::Device::Cuda;
use cudarc::driver::result::memcpy_dtod_async;
use log::debug;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::convert::Into;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::mem::size_of;
use std::ops::Fn;
use std::ops::Index;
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
use crate::e::pending_embedding::PendingEmbedding;
use std::boxed::Box;
use std::sync::Arc;
use std::sync::OnceLock;
/// Dispatches already-claimed rows to the selected encoders without changing their task spans.
pub(crate) fn launch_encode(
    runner: &GpuEncodeRunner,
    lane: &Lane,
    batch: &mut ExecBatch<ResidentStep>,
) -> Result<(), String> {
    if batch.tasks.len() != batch.spans.len()
        || batch.tasks.iter().any(|step| step.embedding.is_some())
    {
        return Err("invalid GPU embedding operations".into());
    }
    let seed = batch.tasks.first().ok_or_else(|| "empty batch".to_string())?;
    let groups = batch
        .batches
        .as_ref()
        .ok_or_else(|| "Embedding batch without token batches".to_string())?;
    let mut choices = Vec::with_capacity(batch.tasks.len());
    let mut work = Vec::new();
    let mut assignments = Vec::new();
    for (step, span) in batch.tasks.iter().zip(&batch.spans) {
        let config = &step.step.node.operation.config;
        let wish = config.precision;
        let (dtype, selected, fallback) = if let Some(profiles) = &runner.profiles {
            let level = wish
                .ok_or_else(|| "Embedding expects a task precision wish".to_string())?;
            match profiles.select(level) {
                Ok(selection) => (selection.0, Some(selection), None),
                Err(reason) => (F32, None, Some(reason)),
            }
        } else {
            let model = gpu_encoder_for(&runner.encoders, config.dtype)
                .ok_or_else(|| "no GPU encoder is registered".to_string())?;
            let dtype = runner
                .encoders
                .iter()
                .find(|(_, id)| id == model)
                .map(|(dtype, _)| *dtype)
                .ok_or_else(|| "unknown GPU encoder registration".to_string())?;
            (dtype, None, Some("encoder calibration is not configured".into()))
        };
        if assignments.len() != span.first_row {
            return Err("non-contiguous GPU encoder task spans".into());
        }
        assignments.resize(assignments.len() + span.rows, dtype);
        if !work.contains(&dtype) {
            work.push(dtype);
        }
        choices.push((wish, dtype, selected, fallback));
    }
    if groups
        .iter()
        .flat_map(|group| &group.positions)
        .any(|&position| position as usize >= assignments.len())
    {
        return Err("GPU encoder row is outside the task spans".into());
    }
    let leases = work
        .iter()
        .map(|dtype| {
            let model = runner
                .encoders
                .iter()
                .find(|(registered, _)| registered == dtype)
                .map(|(_, model)| model)
                .ok_or_else(|| {
                    format!("measured GPU encoder {dtype:?} is not registered")
                })?;
            let lease = gpu_encoder_lease(&runner.sub, model, seed.step.node.task_id.0)?;
            if runner.profiles.is_some()
                && lease.handle.encoder.model.compute_dtype() != *dtype
            {
                lease.release(Instant::now());
                return Err(format!("GPU encoder {model} does not compute in {dtype:?}"));
            }
            Ok(lease)
        })
        .collect::<Result<Vec<_>, _>>()?;
    let mut pooled = Vec::with_capacity(groups.len());
    for (&dtype, lease) in work.iter().zip(&leases) {
        for group in groups {
            if work.len() == 1 {
                pooled
                    .push((
                        group.positions.clone(),
                        gpu_encode_group(&lease.handle, group)?,
                    ));
            } else {
                let selected = encoder_sub_batch(group, &assignments, dtype);
                if selected.rows != 0 {
                    let rows = gpu_encode_group(&lease.handle, &selected)?;
                    pooled.push((selected.positions, rows));
                }
            }
        }
    }
    if leases.len() > 1 {
        for lease in &leases {
            lease.handle.encoder.model.device.synchronize().map_err(|e| e.to_string())?;
        }
    }
    let staged = stage_outputs(
        runner.workspace.as_deref(),
        batch,
        &pooled,
        runner.dimension,
    )?;
    for lease in &leases {
        if let Err(e) = order_after_candle(&lease.handle.encoder.model.device, lane) {
            if let Some(workspace) = runner.workspace.as_deref() {
                for handle in staged.regions.iter().flatten() {
                    workspace.release(*handle);
                }
            }
            return Err(e);
        }
    }
    let device = runner.closer.device;
    for (wish, dtype, selected, fallback) in choices {
        let requested = wish
            .map_or_else(
                || "unspecified".to_string(),
                |level| level.level().to_string(),
            );
        if let Some((_, position, status, count)) = selected {
            debug!(
                "device={device:?} stage=embedding requested={} position={} profiles={count} status={status:?} compute={dtype:?}",
                requested, position.level()
            );
        } else if let Some(reason) = fallback {
            debug!(
                "device={device:?} stage=embedding requested={} status=uncalibrated reason={reason} compute={dtype:?}",
                requested
            );
        }
    }
    let output = Arc::new(PendingEncode {
        groups: pooled,
        leases,
        _copy_source: staged.ordered,
        total: batch.spans.iter().map(|span| span.rows).sum(),
        host_rows: OnceLock::new(),
    });
    for ((step, &span), region) in batch
        .tasks
        .iter_mut()
        .zip(&batch.spans)
        .zip(staged.regions)
    {
        step.embedding = Some(
            Box::new(PendingEmbedding {
                output: Arc::clone(&output),
                span,
                region,
            }),
        );
    }
    Ok(())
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
pub(crate) fn encoder_sub_batch(
    batch: &Batch,
    assignments: &[DTypeD],
    compute: DTypeD,
) -> Batch {
    let mut group = Batch {
        seq_len: batch.seq_len,
        rows: 0,
        input_ids: Vec::new(),
        attention_mask: Vec::new(),
        positions: Vec::new(),
    };
    for (row, &position) in batch.positions.iter().enumerate() {
        if assignments[position as usize] == compute {
            let start = row * group.seq_len;
            let end = start + group.seq_len;
            group.input_ids.extend_from_slice(&batch.input_ids[start..end]);
            group.attention_mask.extend_from_slice(&batch.attention_mask[start..end]);
            group.positions.push(position);
            group.rows += 1;
        }
    }
    group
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
    let none = || StagedOutputs {
        regions: vec![None; batch.tasks.len()],
        ordered: None,
    };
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
        let staged = workspace
            .allocate_rows(span.rows, dim)
            .and_then(|handle| {
                match copy_rows_to_device(
                    &ordered,
                    span.first_row,
                    span.rows,
                    workspace.base + handle.offset(),
                ) {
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
    Ok(StagedOutputs {
        regions,
        ordered: Some(ordered),
    })
}
