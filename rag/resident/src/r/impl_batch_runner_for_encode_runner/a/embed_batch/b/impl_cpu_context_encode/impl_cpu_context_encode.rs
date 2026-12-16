use crate::e::completion_event::CompletionEvent;
use crate::k::cpu_context::CpuContext;
use crate::c::cpu_error::CpuError;
use crate::c::encoder::Encoder;
use crate::e::lane::Lane;
use crate::d::lease_resource::LeaseResource;
use crate::d::loaded_encoder::LoadedEncoder;
use crate::a::model_id::ModelId;
use crate::d::tensor_ref::TensorRef;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::oneshot::oneshot;
use crate::c::cpu_error::CpuError::Encoder as CpuErrorEncoder;
use crate::a::encoder_error::EncoderError::Processing;
use std::ops::Fn;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use std::time::Instant;

impl<'a> CpuContext<'a> {
    /// Loads the encoder if needed, encodes and returns once the output region is written.
    pub(crate) fn encode(
        &self,
        model: &ModelId,
        input: &TensorRef,
        output: &TensorRef,
        rows: usize,
        seq_len: usize,
    ) -> Result<(), CpuError> {
        let lease = self.encoder(model)?;
        let result = (|| {
            let (sender, receiver) = oneshot();
            let event = lease
                .handle()
                .encoder()
                .encode_async(self.lane, input, output, rows, seq_len, vec![sender])
                .map_err(CpuErrorEncoder)?;
            event.wait().map_err(CpuErrorEncoder)?;
            match receiver.recv() {
                Ok(Ok(())) => Ok(()),
                Ok(Err(e)) => Err(CpuErrorEncoder(e)),
                Err(_) => {
                    Err(
                        CpuErrorEncoder(
                            Processing(
                                "encoder result channel closed".to_string(),
                            ),
                        ),
                    )
                }
            }
        })();
        lease.release(Instant::now());
        result
    }
}
