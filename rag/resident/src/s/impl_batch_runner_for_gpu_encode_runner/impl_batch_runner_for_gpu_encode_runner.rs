use crate::a::batch::Batch;
use crate::f::batch_runner::BatchRunner;
use crate::g::chain_input::ChainInput;
use crate::a::d_type_d::DTypeD;
use crate::a::device_class::DeviceClass;
use crate::c::encoder::Encoder;
use crate::h::encoder_profiles::EncoderProfiles;
use crate::l::engine_step::EngineStep;
use crate::b::event_error::EventError;
use crate::b::exec_batch::ExecBatch;
use crate::q::gpu_encode_runner::GpuEncodeRunner;
use crate::p::gpu_subengine::GpuSubengine;
use crate::h::gpu_workspace::GpuWorkspace;
use crate::e::lane::Lane;
use crate::a::launch::Launch;
use crate::d::lease_resource::LeaseResource;
use crate::a::lib_tensor::LibTensor;
use crate::d::loaded_encoder::LoadedEncoder;
use crate::a::model_id::ModelId;
use crate::h::op_meta::OpMeta;
use crate::g::operation_node::OperationNode;
use crate::e::pending_encode::PendingEncode;
use crate::h::planned_operation::PlannedOperation;
use crate::d::ram_data::RamData;
use crate::b::region_handle::RegionHandle;
use crate::m::resident_step::ResidentStep;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::a::row_span::RowSpan;
use crate::n::step_closer::StepCloser;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::a::task_id::TaskId;
use crate::b::transformer_model::TransformerModel;
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::device_embedding_outcome::device_embedding_outcome::device_embedding_outcome;
use crate::s::impl_batch_runner_for_gpu_encode_runner::b::device_rows_step::device_rows_step::device_rows_step;
use crate::o::embedding_outcome::embedding_outcome;
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::gpu_encode_group::gpu_encode_group::gpu_encode_group;
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::gpu_encoder_lease::gpu_encoder_lease;
use crate::s::impl_batch_runner_for_gpu_encode_runner::b::launch_encode::launch_encode::launch_encode;
use crate::c::op_error::op_error;
use crate::a::panic_reason::panic_reason;
use crate::a::launch::Launch::Finished;
use crate::a::launch::Launch::Pending;
use crate::a::operation_kind::OperationKind::Embedding;
use crate::f::step_output::StepOutput::Ram;
use log::warn;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::convert::AsRef;
use std::convert::Into;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::mem::take;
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
use std::sync::Arc;
use std::vec::Vec;
use std::time::Instant;
impl BatchRunner<ResidentStep> for GpuEncodeRunner {
    fn activate(&self) -> Result<(), String> {
        if let Some(profiles) = &self.profiles {
            let sub = Arc::clone(&self.sub);
            let models = self.encoders.clone();
            if let Err(error) = profiles
                .activate(move |dtype, batch| {
                    let model = models
                        .iter()
                        .find(|(registered, _)| *registered == dtype)
                        .map(|(_, model)| model)
                        .ok_or_else(|| {
                            format!("GPU encoder {dtype:?} is not registered")
                        })?;
                    let lease = gpu_encoder_lease(&sub, model, 0)?;
                    if lease.handle.encoder.model.compute_dtype() != dtype {
                        lease.release(Instant::now());
                        return Err(
                            format!("GPU encoder {model} does not compute in {dtype:?}"),
                        );
                    }
                    let result = gpu_encode_group(&lease.handle, batch)
                        .and_then(|rows| {
                            rows.tensor.to_vec2::<f32>().map_err(|e| e.to_string())
                        });
                    lease.release(Instant::now());
                    result
                })
            {
                warn!("{:?} encoder calibration failed: {error}", self.closer.device);
            }
        }
        Ok(())
    }
    fn collect(
        &self,
        _lane: &mut Lane,
        batch: ExecBatch<ResidentStep>,
        result: Result<(), EventError>,
    ) {
        let device = self.closer.device;
        let workspace = self.workspace.as_deref();
        let dim = self.dimension;
        let missing = op_error(device, Embedding, "row was not encoded");
        for mut step in batch.tasks {
            let outcome = match (step.embedding.take(), &result) {
                (None, _) => {
                    Err(
                        op_error(
                            device,
                            Embedding,
                            "embedding operation has no GPU result",
                        ),
                    )
                }
                (Some(binding), Err(error)) => {
                    if let (Some(workspace), Some(region)) = (
                        workspace,
                        binding.region,
                    ) {
                        workspace.release(region);
                    }
                    Err(op_error(device, Embedding, error.cause.clone()))
                }
                (Some(binding), Ok(())) => {
                    match (binding.region, workspace) {
                        (Some(region), Some(workspace)) => {
                            device_embedding_outcome(
                                &step,
                                binding.span,
                                region,
                                dim,
                                device,
                                workspace,
                            )
                        }
                        (Some(_), None) => {
                            Err(
                                op_error(
                                    device,
                                    Embedding,
                                    "a staged output has no workspace",
                                ),
                            )
                        }
                        (None, _) => {
                            let output = &binding.output;
                            let rows = output
                                .host_rows
                                .get_or_init(|| {
                                    catch_unwind(
                                            AssertUnwindSafe(|| pooled_rows(output, output.total)),
                                        )
                                        .unwrap_or_else(|payload| Err(
                                            panic_reason(payload.as_ref()),
                                        ))
                                });
                            match rows {
                                Ok(rows) => {
                                    embedding_outcome(
                                            &step,
                                            binding.span,
                                            rows,
                                            dim,
                                            device,
                                            &missing,
                                        )
                                        .map(Ram)
                                }
                                Err(reason) => {
                                    Err(op_error(device, Embedding, reason.clone()))
                                }
                            }
                        }
                    }
                }
            };
            self.closer.close_output(&mut step, outcome);
        }
    }
    fn discard(&self, batch: &mut ExecBatch<ResidentStep>) {
        let workspace = self.workspace.as_deref();
        for step in &mut batch.tasks {
            if let Some(binding) = step.embedding.take() {
                if let (Some(workspace), Some(region)) = (workspace, binding.region) {
                    workspace.release(region);
                }
            }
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
        let launched = catch_unwind(
                AssertUnwindSafe(|| launch_encode(self, lane, batch)),
            )
            .unwrap_or_else(|payload| Err(panic_reason(payload.as_ref())));
        match launched {
            Ok(()) => Pending,
            Err(reason) => {
                let error = op_error(self.closer.device, Embedding, reason);
                for mut step in take(&mut batch.tasks) {
                    self.closer.close(&mut step, Err(error.clone()));
                }
                Finished
            }
        }
    }
}
/// Host copy of the pooled rows of a completed batch; `result[p]` is concatenated row `p`.
fn pooled_rows(
    pending: &PendingEncode,
    total: usize,
) -> Result<Vec<Option<Vec<f32>>>, String> {
    let mut rows = vec![None; total];
    for (positions, tensor) in &pending.groups {
        let values: Vec<Vec<f32>> = tensor.tensor.to_vec2().map_err(|e| e.to_string())?;
        if values.len() != positions.len() {
            return Err(
                format!("{} pooled rows for {} positions", values.len(), positions.len()),
            );
        }
        for (position, row) in positions.iter().zip(values) {
            let Some(slot) = rows.get_mut(*position as usize) else {
                return Err(
                    format!("row position {position} is outside of {total} rows"),
                );
            };
            *slot = Some(row);
        }
    }
    Ok(rows)
}
