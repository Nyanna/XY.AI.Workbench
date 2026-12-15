use crate::a::access_error::AccessError;
use crate::c::access_region::AccessRegion;
use crate::e::completion_event::CompletionEvent;
use crate::a::d_type::DTypeD;
use crate::c::encoder::Encoder;
use crate::a::encoder_error::EncoderError;
use crate::b::error_slot::ErrorSlot;
use crate::d::event::Event;
use crate::b::event_signal::EventSignal;
use crate::r::impl_batch_runner_for_encode_runner::b::impl_cpu_context_encode::c::impl_encoder_encode_async::a::job_encoder_interface::JobEncoderInterface;
use crate::e::lane::Lane;
use crate::b::layout::LayoutLayout;
use crate::b::pool_norm::PoolNorm;
use crate::a::pool_norm_error::PoolNormError;
use crate::r::impl_batch_runner_for_encode_runner::b::impl_cpu_context_encode::c::impl_encoder_encode_async::a::pool_norm_output::PoolNormOutput;
use crate::a::pooling::Pooling;
use crate::a::projection::Projection;
use crate::a::projection_error::ProjectionError;
use crate::c::signal_on_drop::SignalOnDrop;
use crate::r::impl_batch_runner_for_encode_runner::b::impl_cpu_context_encode::a::task_outcome::TaskOutcome;
use crate::r::impl_batch_runner_for_encode_runner::b::impl_cpu_context_encode::b::task_sender::TaskSender;
use crate::d::tensor_ref::TensorRef;
use crate::a::transformer_error::TransformerError;
use crate::b::transformer_model::TransformerModel;
use crate::b::incompatible_encoder_interface::incompatibleEncoderInterface;
use crate::a::lock::lock;
use crate::a::panic_payload_text::panic_payload_text;
use crate::r::impl_batch_runner_for_encode_runner::b::impl_cpu_context_encode::c::impl_encoder_encode_async::a::to_storage_bytes::to_storage_bytes::to_storage_bytes;
use log::warn;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::convert::AsRef;
use std::convert::From;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::marker::Send;
use std::ops::DerefMut;
use std::option::Option::None;
use std::option::Option::Some;
use std::panic::AssertUnwindSafe;
use std::panic::catch_unwind;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::sync::Arc;
use std::sync::Mutex;
use std::vec::Vec;
use crate::a::encoder_error::EncoderError::Processing;
use crate::a::pooling::Pooling::Cls;
use crate::a::pooling::Pooling::Mean;
use crate::a::pooling::Pooling::PerToken;
use std::any::Any;

impl Encoder {
    pub(crate) fn encode_async(
        &self,
        lane: &Lane,
        input: &TensorRef,
        output: &TensorRef,
        rows: usize,
        seq_len: usize,
        senders: Vec<TaskSender>,
    ) -> Result<CompletionEvent, EncoderError> {
        let _ = lane;
        check_tensor("input", input, &[2, rows, seq_len], DTypeD::U32)?;
        let out_shape: Vec<usize> = match self.pooling {
            Mean | Cls => vec![rows, self.output_dim()],
            PerToken => vec![rows, seq_len, self.output_dim()],
        };
        check_tensor("output", output, &out_shape, self.storage_dtype)?;
        let (event, signal) = Event::cpu();
        let error: ErrorSlot = Arc::new(Mutex::new(None));
        let job = JobEncoderInterface {
            model: Arc::clone(&self.model),
            projection: self.projection.clone(),
            pool_norm: self.pool_norm,
            dtype: self.storage_dtype,
            input: input.clone(),
            output: output.clone(),
            rows,
            seq_len,
        };
        run_jobEncoderInterface(job, senders, Arc::clone(&error), signal);
        Ok(CompletionEvent { event, error })
    }
}

pub(crate) fn check_tensor(
    what: &'static str,
    t: &TensorRef,
    shape: &[usize],
    dtype: DTypeD,
) -> Result<(), EncoderError> {
    let layout = t.layout();
    if layout.shape() != shape {
        return Err(
            incompatibleEncoderInterface(what, format!("{shape:?}"), format!("{:?}", layout.shape())),
        );
    }
    if layout.dtype() != dtype {
        return Err(
            incompatibleEncoderInterface(what, dtype.to_safetensors(), layout.dtype().to_safetensors()),
        );
    }
    if !layout.is_contiguous() {
        return Err(
            incompatibleEncoderInterface(what, "contiguous", format!("strides {:?}", layout.strides())),
        );
    }
    Ok(())
}

pub(crate) fn execute(job: &JobEncoderInterface) -> Result<(), String> {
    let cells = job
        .rows
        .checked_mul(job.seq_len)
        .ok_or_else(|| "rows * seq_len overflows".to_string())?;
    let words = cells
        .checked_mul(2)
        .ok_or_else(|| "2 * rows * seq_len overflows".to_string())?;
    let byte_len = job.input.layout().byte_len();
    if byte_len != words * 4 {
        return Err(format!("input has {byte_len} bytes, expected {}", words * 4));
    }
    let mut raw = vec![0u8; byte_len];
    job.input
        .region()
        .read(job.input.offset_bytes(), &mut raw)
        .map_err(|e| e.to_string())?;
    let values: Vec<u32> = raw
        .chunks_exact(4)
        .map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]]))
        .collect();
    let (ids, mask) = values.split_at(cells);
    let dim = job.model.dimension();
    if dim == 0 {
        return Err("model dimension is zero".to_string());
    }
    let hidden = job
        .model
        .encode(ids, mask, job.rows, job.seq_len)
        .map_err(|e| e.to_string())?;
    if hidden.len() != cells * dim {
        return Err(
            format!("encoder returned {} values, expected {}", hidden.len(), cells * dim),
        );
    }
    let hidden = match &job.projection {
        Some(p) => {
            let tokens: Vec<Vec<f32>> = hidden
                .chunks_exact(dim)
                .map(<[f32]>::to_vec)
                .collect();
            p.apply(&tokens).map_err(|e| e.to_string())?.into_iter().flatten().collect()
        }
        None => hidden,
    };
    let mask_u8: Vec<u8> = mask.iter().map(|&m| u8::from(m != 0)).collect();
    let pooled = job
        .pool_norm
        .apply(&hidden, &mask_u8, job.rows, job.seq_len)
        .map_err(|e| e.to_string())?;
    let expected = job.output.layout().elem_count();
    if pooled.vectors.len() != expected {
        return Err(
            format!(
                "result has {} values, output holds {expected}", pooled.vectors.len()
            ),
        );
    }
    let bytes = to_storage_bytes(&pooled.vectors, job.dtype)?;
    if bytes.is_empty() {
        return Ok(());
    }
    job.output
        .region()
        .write(job.output.offset_bytes(), &bytes)
        .map_err(|e| e.to_string())
}

pub(crate) fn panic_text(payload: &(dyn Any + Send)) -> String {
    match panic_payload_text(payload) {
        Some(s) => format!("panic: {s}"),
        None => "panic".to_string(),
    }
}

pub(crate) fn run_jobEncoderInterface(job: JobEncoderInterface, senders: Vec<TaskSender>, error: ErrorSlot, signal: EventSignal) {
    let _signal = SignalOnDrop(signal);
    let result = match catch_unwind(AssertUnwindSafe(|| execute(&job))) {
        Ok(r) => r,
        Err(payload) => Err(panic_text(payload.as_ref())),
    };
    let outcome: TaskOutcome = match result {
        Ok(()) => Ok(()),
        Err(text) => {
            warn!("embedding batch failed: {text}");
            let e = Processing(text);
            *lock(&error) = Some(e.clone());
            Err(e)
        }
    };
    for sender in senders {
        let _ = sender.send(outcome.clone());
    }
}
