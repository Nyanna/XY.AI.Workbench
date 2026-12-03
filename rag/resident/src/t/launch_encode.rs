use crate::b::exec_batch::ExecBatch;
use crate::e::init_request::InitRequest;
use crate::e::lane::Lane;
use crate::t::gpu_encode_runner::GpuEncodeRunner;
use crate::t::gpu_encoder_for::gpu_encoder_for;
use crate::t::order_after_candle::order_after_candle;
use crate::t::pending_encode::PendingEncode;
use crate::t::pool_on_device::pool_on_device;
use crate::t::resident_engine_types::ResidentStep;
use std::clone::Clone;
use std::mem::drop;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::time::Instant;
use std::vec::Vec;
use crate::t::stage_outputs::stage_outputs;
use std::iter::Iterator;
use std::option::Option::Some;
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
        InitRequest::Ready(lease) => lease,
        InitRequest::Started(ticket) => {
            drop(ticket);
            return Err(format!("encoder {model} is not loaded"));
        }
        InitRequest::Loading => return Err(format!("encoder {model} is still loading")),
        InitRequest::Backoff { .. } => {
            return Err(format!("encoder {model} failed to load"));
        }
        InitRequest::Unavailable => return Err(format!("encoder {model} is unavailable")),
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
