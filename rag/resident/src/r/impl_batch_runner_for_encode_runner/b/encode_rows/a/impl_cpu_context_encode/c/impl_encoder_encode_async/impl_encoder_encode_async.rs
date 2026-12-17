use crate::e::completion_event::CompletionEvent;
use crate::a::d_type_d::DTypeD;
use crate::c::encoder::Encoder;
use crate::a::encoder_error::EncoderError;
use crate::b::error_slot::ErrorSlot;
use crate::d::event::Event;
use crate::b::event_signal::EventSignal;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::impl_encoder_encode_async::a::job_encoder_interface::JobEncoderInterface;
use crate::e::lane::Lane;
use crate::b::layout_layout::LayoutLayout;
use crate::b::pool_norm::PoolNorm;
use crate::a::projection::Projection;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::b::task_sender::TaskSender;
use crate::d::tensor_ref::TensorRef;
use crate::b::transformer_model::TransformerModel;
use crate::b::incompatible_encoder_interface::incompatibleEncoderInterface;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::run_job_encoder_interface::run_jobEncoderInterface;
use crate::a::pooling::Pooling::Cls;
use crate::a::pooling::Pooling::Mean;
use crate::a::pooling::Pooling::PerToken;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::option::Option::None;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Arc;
use std::sync::Mutex;
use std::vec::Vec;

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
