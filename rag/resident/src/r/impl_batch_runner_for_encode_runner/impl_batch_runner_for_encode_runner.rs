use crate::a::batch::Batch;
use crate::f::batch_runner::BatchRunner;
use crate::a::calibration_status::CalibrationStatus;
use crate::g::chain_input::ChainInput;
use crate::k::cpu_context::CpuContext;
use crate::c::cpu_error::CpuError;
use crate::j::cpu_subengine::CpuSubengine;
use crate::a::d_type_d::DTypeD;
use crate::o::encode_runner::EncodeRunner;
use crate::c::encoder::Encoder;
use crate::h::encoder_profiles::EncoderProfiles;
use crate::l::engine_step::EngineStep;
use crate::b::event_error::EventError;
use crate::b::exec_batch::ExecBatch;
use crate::e::lane::Lane;
use crate::b::lane_config::LaneConfig;
use crate::a::launch::Launch;
use crate::d::lease_resource::LeaseResource;
use crate::d::loaded_encoder::LoadedEncoder;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::model_id::ModelId;
use crate::h::op_meta::OpMeta;
use crate::e::operation_config::OperationConfig;
use crate::g::operation_node::OperationNode;
use crate::h::planned_operation::PlannedOperation;
use crate::a::precision::Precision;
use crate::d::ram_data::RamData;
use crate::m::resident_step::ResidentStep;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::n::step_closer::StepCloser;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::b::transformer_model::TransformerModel;
use crate::c::cpu_op_error::cpu_op_error;
use crate::r::impl_batch_runner_for_encode_runner::c::embed_batch::embed_batch;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::encode_rows::encode_rows;
use crate::a::panic_reason::panic_reason;
use crate::n::rows_step::rows_step;
use crate::a::device_handle::DeviceHandle::Cpu;
use crate::a::lane_kind::LaneKind::Query;
use crate::a::launch::Launch::Finished;
use crate::a::operation_kind::OperationKind::Embedding;
use log::debug;
use log::warn;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::convert::AsRef;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::mem::take;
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
use std::time::Instant;
use std::vec::Vec;

impl BatchRunner<ResidentStep> for EncodeRunner {
    fn activate(&self) -> Result<(), String> {
        if let Some(profiles) = &self.profiles {
            let sub = Arc::clone(&self.sub);
            let model = ModelId(profiles.model.model_id.clone());
            let dimension = self.dimension;
            if let Err(error) = profiles
                .activate(move |dtype, batch| {
                    let lane = Lane::new(LaneConfig::preset(Query, Cpu), None);
                    let ctx = CpuContext::new(&sub, &lane);
                    let lease = ctx.encoder(&model).map_err(|error| error.to_string())?;
                    let actual = lease.handle().encoder().model.compute_dtype();
                    lease.release(Instant::now());
                    if actual != dtype {
                        return Err(
                            format!(
                                "CPU encoder computes in {actual:?}, expected {dtype:?}"
                            ),
                        );
                    }
                    encode_rows(&ctx, &model, batch, dimension)
                })
            {
                warn!("CPU encoder calibration failed: {error}");
            }
        }
        Ok(())
    }

    fn collect(
        &self,
        _lane: &mut Lane,
        _batch: ExecBatch<ResidentStep>,
        _result: Result<(), EventError>,
    ) {}

    fn run(&self, lane: &mut Lane, batch: &mut ExecBatch<ResidentStep>) -> Launch {
        let ctx = CpuContext::new(&self.sub, lane);
        let embedding = batch
            .tasks
            .first()
            .is_some_and(|step| step.step.node.operation.kind() == Embedding);
        if !embedding {
            let steps = take(&mut batch.tasks);
            self.closer.run_each(steps, |step| rows_step(step, self.dimension));
            return Finished;
        }
        let selections = if let Some(profiles) = &self.profiles {
            let Some(selections) = batch
                .tasks
                .iter()
                .map(|step| {
                    step.step
                        .node
                        .operation
                        .config
                        .precision
                        .map(|wish| (wish, profiles.select(wish)))
                })
                .collect::<Option<Vec<_>>>() else {
                self.closer
                    .run_each(
                        take(&mut batch.tasks),
                        |_| Err(
                            cpu_op_error(
                                Embedding,
                                "Embedding expects a task precision wish",
                            ),
                        ),
                    );
                return Finished;
            };
            selections
        } else {
            Vec::new()
        };
        let view: &ExecBatch<ResidentStep> = batch;
        let outcomes = catch_unwind(AssertUnwindSafe(|| embed_batch(&ctx, view)))
            .unwrap_or_else(|payload| {
                let reason = panic_reason(payload.as_ref());
                view.tasks
                    .iter()
                    .map(|_| Err(cpu_op_error(Embedding, reason.clone())))
                    .collect()
            });
        for ((wish, selection), outcome) in selections.into_iter().zip(&outcomes) {
            if outcome.is_ok() {
                match selection {
                    Ok((dtype, position, status, count)) => {
                        debug!(
                            "device=cpu stage=embedding requested={} position={} profiles={count} status={status:?} compute={dtype:?}",
                            wish.level(), position.level()
                        )
                    }
                    Err(reason) => {
                        debug!(
                            "device=cpu stage=embedding requested={} status=uncalibrated reason={reason} compute=F32",
                            wish.level()
                        )
                    }
                }
            }
        }
        let mut outcomes = outcomes.into_iter();
        for mut step in take(&mut batch.tasks) {
            let outcome = outcomes
                .next()
                .unwrap_or_else(|| {
                    Err(cpu_op_error(Embedding, "no result for the task"))
                });
            self.closer.close(&mut step, outcome);
        }
        Finished
    }
}
