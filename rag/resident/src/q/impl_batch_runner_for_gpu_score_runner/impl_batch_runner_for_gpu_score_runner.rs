use crate::a::access_error::AccessError;
use crate::c::access_region::AccessRegion;
use crate::f::batch_runner::BatchRunner;
use crate::g::chain_input::ChainInput;
use crate::a::d_type::DTypeD;
use crate::a::device_class::DeviceClass;
use crate::a::driver_launcher_driver::DriverLauncherDriver;
use crate::l::engine_step::EngineStep;
use crate::q::impl_batch_runner_for_gpu_score_runner::a::enqueued_score::EnqueuedScore;
use crate::a::ensure_summary::EnsureSummary;
use crate::a::entry_id::EntryId;
use crate::b::entry_ref::EntryRef;
use crate::d::event::Event;
use crate::b::event_error::EventError;
use crate::b::exec_batch::ExecBatch;
use crate::b::gpu_dtypes::GPU_DTYPES;
use crate::d::gpu_kernel_error::GpuKernelError;
use crate::h::gpu_kernels::GpuKernels;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::p::gpu_score_runner::GpuScoreRunner;
use crate::k::gpu_services::GpuServices;
use crate::h::gpu_workspace::GpuWorkspace;
use crate::b::hit_result::HitResult;
use crate::d::index::Index;
use crate::a::index_id::IndexId;
use crate::o::index_memory::IndexMemory;
use crate::n::index_operations::IndexOperations;
use crate::g::index_store::IndexStore;
use crate::l::inner_state::InnerState;
use crate::a::kernel_params::KernelParams;
use crate::g::kernel_register::KernelRegister;
use crate::e::lane::Lane;
use crate::a::launch::Launch;
use crate::b::norm_cache::NormCache;
use crate::h::op_meta::OpMeta;
use crate::a::operation_kind::OperationKind;
use crate::g::operation_node::OperationNode;
use crate::e::pending_score::PendingScore;
use crate::h::planned_operation::PlannedOperation;
use crate::a::precision::Precision;
use crate::c::precision_profile::PrecisionProfile;
use crate::a::profile_selector::ProfileSelector;
use crate::d::ram_data::RamData;
use crate::a::reconcile_summary::ReconcileSummary;
use crate::b::region_handle::RegionHandle;
use crate::e::residency_backend::ResidencyBackend;
use crate::d::residency_directory::ResidencyDirectory;
use crate::c::resident_reconcile::ResidentReconcile;
use crate::q::impl_batch_runner_for_gpu_score_runner::a::resident_ring::ResidentRing;
use crate::m::resident_step::ResidentStep;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::b::ring_entry::RingEntry;
use crate::a::row_span::RowSpan;
use crate::d::scope::Scope;
use crate::q::impl_batch_runner_for_gpu_score_runner::a::score_launch::ScoreLaunch;
use crate::q::impl_batch_runner_for_gpu_score_runner::a::score_layout::ScoreLayout;
use crate::c::scored_hit_result::ScoredHitResult;
use crate::a::scoring::Scoring;
use crate::b::similarity_error::SimilarityError;
use crate::e::similarity_params::SimilarityParams;
use crate::f::similarity_request::SimilarityRequest;
use crate::a::source_error_similarity::SourceErrorSimilarity;
use crate::a::stamp::Stamp;
use crate::n::step_closer::StepCloser;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::a::task_id::TaskId;
use crate::a::vram_table::VramTable;
use crate::q::impl_batch_runner_for_gpu_score_runner::a::close_gap::close_gap::close_gap;
use crate::a::lock::lock;
use crate::c::op_error::op_error;
use crate::a::panic_reason::panic_reason;
use crate::c::rank_order_similarity::rank_orderSimilarity;
use crate::q::impl_batch_runner_for_gpu_score_runner::a::scored_hits::scored_hits;
use crate::q::impl_batch_runner_for_gpu_score_runner::a::scoring_dtype::scoring_dtype::scoring_dtype;
use crate::n::similarity_request_fn::similarity_request;
use crate::n::top_k_step::top_k_step;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::convert::AsRef;
use std::convert::TryFrom;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::ops::Deref;
use std::ops::DerefMut;
use std::ops::Fn;
use std::ops::FnMut;
use std::ops::IndexMut;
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
use std::sync::atomic::Ordering;
use std::vec::Vec;
use crate::q::impl_batch_runner_for_gpu_score_runner::gpu_scoring_calibration::supports_dense_profile;
use crate::a::launch::Launch::Finished;
use crate::a::launch::Launch::Pending;
use crate::a::operation_kind::OperationKind::Similarity;
use crate::a::operation_kind::OperationKind::TopK;
use crate::a::scoring::Scoring::DotProduct;
use crate::b::similarity_error::SimilarityError::EmptyQueryVector;
use crate::b::similarity_error::SimilarityError::Source;
use crate::d::scope::Scope::All;
use crate::q::impl_batch_runner_for_gpu_score_runner::a::score_launch::ScoreLaunch::InFlight;
use crate::q::impl_batch_runner_for_gpu_score_runner::a::score_launch::ScoreLaunch::Settled;
use log::debug;
use log::warn;
use std::mem::take;
use std::sync::atomic::Ordering::SeqCst;
impl BatchRunner<ResidentStep> for GpuScoreRunner {
    fn collect(
        &self,
        _lane: &mut Lane,
        batch: ExecBatch<ResidentStep>,
        result: Result<(), EventError>,
    ) {
        let device = self.closer.device;
        let mut completed = 0;
        let mut finished = Vec::with_capacity(batch.tasks.len());
        for step in batch.tasks {
            let pending = lock(&self.pending).remove(&step.step.node.task_id);
            let outcome = match (pending, &result) {
                (None, _) => {
                    Err(
                        op_error(
                            device,
                            Similarity,
                            "the scoring was not launched",
                        ),
                    )
                }
                (Some(pending), Err(e)) => {
                    completed += 1;
                    self.workspace.release(pending.region);
                    Err(op_error(device, Similarity, e.cause.clone()))
                }
                (Some(pending), Ok(())) => {
                    completed += 1;
                    let settled = catch_unwind(
                            AssertUnwindSafe(|| settle_score(self, &pending)),
                        )
                        .unwrap_or_else(|payload| {
                            Err(
                                op_error(
                                    device,
                                    Similarity,
                                    panic_reason(payload.as_ref()),
                                ),
                            )
                        });
                    self.workspace.release(pending.region);
                    settled
                }
            };
            finished.push((step, outcome));
        }
        if completed > 0 {
            let mut in_flight = lock(&self.in_flight);
            *in_flight = in_flight.saturating_sub(completed);
            if *in_flight == 0 {
                close_gap(self);
            }
        }
        for (mut step, outcome) in finished {
            self.closer.close(&mut step, outcome.map(RamData::ScoredHitResult));
        }
    }
    fn discard(&self, batch: &ExecBatch<ResidentStep>) {
        let mut completed = 0;
        for step in &batch.tasks {
            if let Some(pending) = lock(&self.pending).remove(&step.step.node.task_id) {
                self.workspace.release(pending.region);
                completed += 1;
            }
        }
        let mut in_flight = lock(&self.in_flight);
        *in_flight = in_flight.saturating_sub(completed);
        if *in_flight == 0 {
            close_gap(self);
        }
    }
    fn activate(&self) -> Result<(), String> {
        if let Some(calibration) = &self.calibration {
            if self.store.index().dtype() != DTypeD::F16 {
                return Ok(());
            }
            if let Err(error) = calibration.cache.activate(&calibration.measure) {
                warn!("{:?} scorer activation failed: {error}", self.closer.device);
            }
        }
        Ok(())
    }
    fn run(&self, lane: &mut Lane, batch: &mut ExecBatch<ResidentStep>) -> Launch {
        let device = self.closer.device;
        let steps = take(&mut batch.tasks);
        let spans = take(&mut batch.spans);
        let mut launched = Vec::new();
        let mut launched_spans = Vec::new();
        for (mut step, span) in steps.into_iter().zip(spans) {
            let kind = step.step.node.operation.kind();
            let outcome = match kind {
                TopK => {
                    catch_unwind(AssertUnwindSafe(|| top_k_step(&step)))
                        .unwrap_or_else(|payload| {
                            Err(op_error(device, kind, panic_reason(payload.as_ref())))
                        })
                }
                Similarity => {
                    let started = catch_unwind(
                            AssertUnwindSafe(|| launch_score(self, lane, &step)),
                        )
                        .unwrap_or_else(|payload| {
                            Err(op_error(device, kind, panic_reason(payload.as_ref())))
                        });
                    match started {
                        Ok(InFlight(pending)) => {
                            lock(&self.pending).insert(step.step.node.task_id, pending);
                            launched.push(step);
                            launched_spans.push(span);
                            continue;
                        }
                        Ok(Settled(result)) => {
                            Ok(RamData::ScoredHitResult(result))
                        }
                        Err(error) => Err(error),
                    }
                }
                other => {
                    Err(
                        op_error(
                            device,
                            other,
                            "the scorer resource runs Similarity and TopK only",
                        ),
                    )
                }
            };
            self.closer.close(&mut step, outcome);
        }
        if launched.is_empty() {
            return Finished;
        }
        batch.tasks = launched;
        batch.spans = launched_spans;
        Pending
    }
}
/// Launches `dense_dot` for rows of `dim` values on `lane`. The kernel is compiled per
/// dimension, so only the dimensions listed here have an instance.
pub(crate) fn dense_dot_for_dim(
    dim: usize,
    register: &Arc<KernelRegister>,
    lane: &mut Lane,
    dtype: DTypeD,
    params: &KernelParams,
) -> Result<Event, String> {
    macro_rules! launch_for {
        ($($dim:literal),+) => {
            match dim { $($dim => GpuKernels::<$dim > ::new(Arc::clone(register),
            Arc::new(DriverLauncherDriver)).dense_dot(lane, dtype, params, 0),)+ _ =>
            return
            Err(format!("no dense scoring kernel is built for rows of {dim} values")), }
        };
    }
    launch_for!(8, 16, 32, 64, 128, 256, 384, 512, 768, 1024, 1536, 2048, 3072, 4096)
        .map_err(|e| format!("dense_dot: {e:?}"))
}
/// Writes the slot ring and the query into a workspace region and launches `dense_dot` over the
/// ring on `lane`. The region is released again if anything fails.
fn enqueue_score(
    runner: &GpuScoreRunner,
    lane: &mut Lane,
    query: &[f32],
    ring: &[RingEntry],
    table: VramTable,
    dtype: DTypeD,
) -> Result<EnqueuedScore, String> {
    let workspace = &runner.workspace;
    let widest = ScoreLayout::new(ring.len(), query.len(), 0);
    let region = workspace.allocate_bytes(widest.len + 16)?;
    let launched: Result<EnqueuedScore, String> = (|| {
        let at = workspace.base + region.offset();
        let layout = ScoreLayout::new(ring.len(), query.len(), at);
        let mut bytes = vec![0u8; layout.len];
        for (i, item) in ring.iter().enumerate() {
            let start = layout.slots + i * 4;
            bytes[start..start + 4].copy_from_slice(&item.slot.to_le_bytes());
        }
        for (i, value) in query.iter().enumerate() {
            let start = layout.query + i * 4;
            bytes[start..start + 4].copy_from_slice(&value.to_le_bytes());
        }
        workspace
            .region
            .write(region.offset() as usize, &bytes)
            .map_err(|e| format!("workspace write: {e}"))?;
        let address = |offset: usize| at + offset as u64;
        let count = u32::try_from(ring.len())
            .map_err(|_| format!("{} slots exceed the scoring ring", ring.len()))?;
        let params = KernelParams {
            slots_addr: address(layout.slots),
            segments_addr: table.segments_addr,
            query_addr: address(layout.query),
            out_addr: address(layout.scores),
            completed_addr: address(layout.counters + 8),
            block_ctr_addr: address(layout.counters),
            ring_cap: count,
            head: 0,
            tail: count,
            segment_count: table.segment_count,
            query_len: 1,
            _reserved: 0,
        };
        let event = dense_dot_for_dim(
            query.len(),
            &runner.kernels,
            lane,
            dtype,
            &params,
        )?;
        Ok(EnqueuedScore {
            region,
            scores_at: region.offset() as usize + layout.scores,
            event,
        })
    })();
    if launched.is_err() {
        workspace.release(region);
    }
    launched
}
/// Starts a Similarity step: the entries are made resident, the query is scored against every
/// resident slot on `lane`. Contract errors are those of the CPU reference.
fn launch_score(
    runner: &GpuScoreRunner,
    lane: &mut Lane,
    step: &ResidentStep,
) -> Result<ScoreLaunch, ResidentTaskError> {
    let device = runner.closer.device;
    let fail = |reason: String| op_error(device, Similarity, reason);
    let request = similarity_request(step, device, &runner.store.id)?;
    let (query, params) = (request.query, request.params);
    if query.is_empty() {
        return Err(
            fail(
                EmptyQueryVector {
                    query: 0,
                }
                    .to_string(),
            ),
        );
    }
    let source = |reason: String| {
        fail(Source(SourceErrorSimilarity(reason)).to_string())
    };
    if params.index != runner.store.id {
        return Err(
            source(format!("index {} is not index {}", params.index, runner.store.id)),
        );
    }
    if params.scope != All {
        return Err(source(format!("scope {:?} is not supported", params.scope)));
    }
    if query.len() != runner.dimension {
        return Ok(
            Settled(ScoredHitResult {
                scored_count: 0,
                dropped_count: 0,
                hits: Vec::new(),
            }),
        );
    }
    let index = runner.store.index();
    let storage = index.dtype();
    let selection = if let Some(calibration) = &runner.calibration {
        if storage != DTypeD::F16 {
            return Err(
                fail(
                    "dense CUDA calibration requires an FP16 document layout".to_string(),
                ),
            );
        }
        let active = calibration.cache.ready().map_err(&fail)?;
        let profile = runner
            .selector
            .select(params.precision, &active.record.profiles)
            .map_err(|error| fail(format!("GPU dense profile: {error:?}")))?;
        if storage != DTypeD::F16 || !supports_dense_profile(profile) {
            return Err(
                fail(
                    "calibrated dense kernel does not support the index layout"
                        .to_string(),
                ),
            );
        }
        Some((profile.position, active.status, active.record.profiles.len()))
    } else {
        None
    };
    let dtype = if selection.is_some() {
        DTypeD::F16
    } else {
        scoring_dtype(&runner.selector, &runner.profiles, params.precision, storage)
    };
    if !GPU_DTYPES.contains(&dtype) {
        return Err(fail(format!("no scoring kernel reads {dtype:?} documents")));
    }
    let mut in_flight = lock(&runner.in_flight);
    prepare_mirror(runner, *in_flight == 0).map_err(&fail)?;
    let ring = resident_ring(&runner.memory.gpu, &index.stamps());
    if ring.entries.is_empty() {
        return Ok(
            Settled(ScoredHitResult {
                scored_count: 0,
                dropped_count: ring.dropped,
                hits: Vec::new(),
            }),
        );
    }
    let document_norms = if params.scoring == DotProduct {
        Vec::new()
    } else {
        runner.norms.squared_norms(&*index, storage, &ring.entries).map_err(&fail)?
    };
    let table = runner
        .memory
        .gpu
        .sync_to_vram(lane)
        .map_err(|e| fail(format!("segment table: {e}")))?;
    let enqueued = catch_unwind(
            AssertUnwindSafe(|| {
                enqueue_score(runner, lane, query, &ring.entries, table, dtype)
            }),
        )
        .unwrap_or_else(|payload| Err(panic_reason(payload.as_ref())))
        .map_err(&fail)?;
    if let Some((position, status, count)) = selection {
        debug!(
            "device={device:?} stage=similarity requested={} position={} profiles={count} status={status:?} kernel=dense_dot storage=F16 accumulation=F32",
            params.precision.level(), position.level()
        );
    }
    *in_flight += 1;
    Ok(
        InFlight(PendingScore {
            ring: ring.entries,
            document_norms,
            query: query.to_vec(),
            scoring: params.scoring,
            dropped: ring.dropped,
            region: enqueued.region,
            scores_at: enqueued.scores_at,
            _event: enqueued.event,
        }),
    )
}
/// Makes the entries of the index resident and published before they are scored. While no
/// scoring is in flight (`idle`) the mirror is also brought up to date with the RAM index and
/// the queued binds are applied; otherwise it is left as it is, because a running kernel reads it.
/// The change signal of the index only exists once a reconciliation ran, so the first one is
/// unconditional.
fn prepare_mirror(runner: &GpuScoreRunner, idle: bool) -> Result<(), String> {
    let ops = &runner.memory.ops;
    if idle && (!runner.watching.load(SeqCst) || ops.pending()) {
        let outcome = ops.reconcile().map_err(|e| format!("reconcile: {e}"))?;
        if outcome.is_none() {
            return Err(format!("index {} no longer exists", runner.store.id));
        }
        runner.watching.store(true, SeqCst);
    }
    ops.ensure(&All).map_err(|e| format!("residency: {e}"))?;
    if idle {
        close_gap(runner);
    }
    Ok(())
}
/// Slots of the entries of `stamps` (the RAM index) in the mirror of `gpu`; an entry the mirror
/// does not hold counts as dropped, an entry whose slot holds an older stamp is marked stale.
fn resident_ring(gpu: &GpuManager, stamps: &[(EntryId, Stamp)]) -> ResidentRing {
    let mut entries = Vec::with_capacity(stamps.len());
    let mut dropped = 0;
    for &(entry, current) in stamps {
        let resident = lock(gpu.inner.services.residency()).get(entry);
        match (gpu.global_slot_of(entry), resident) {
            (Some(slot), Some(resident)) => {
                entries
                    .push(RingEntry {
                        entry,
                        slot,
                        resident: resident.stamp,
                        stale: resident.stamp != current,
                    });
            }
            _ => dropped += 1,
        }
    }
    ResidentRing { entries, dropped }
}
/// Reads the scores of a completed launch, assigns the slots to their entries and ranks the hits.
/// A slot that no longer holds the entry it was launched for has been reused in the meantime;
/// its hit is dropped. The workspace region stays with the caller.
fn settle_score(
    runner: &GpuScoreRunner,
    pending: &PendingScore,
) -> Result<ScoredHitResult, ResidentTaskError> {
    let fail = |reason: String| {
        op_error(runner.closer.device, Similarity, reason)
    };
    let mut bytes = vec![0u8; pending.ring.len() * 4];
    runner
        .workspace
        .region
        .read(pending.scores_at, &mut bytes)
        .map_err(|e| fail(format!("scores: {e}")))?;
    let dots: Vec<f32> = bytes
        .chunks_exact(4)
        .map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
        .collect();
    let scored = scored_hits(
        pending.scoring,
        &pending.query,
        &pending.ring,
        &dots,
        &pending.document_norms,
    );
    let mut dropped = pending.dropped;
    let mut hits = Vec::with_capacity(scored.len());
    for (hit, item) in scored.into_iter().zip(&pending.ring) {
        let holder = runner.memory.gpu.entry_at_global_slot(item.slot);
        if holder.is_some_and(|holder| holder.entry == item.entry) {
            hits.push(hit);
        } else {
            dropped += 1;
        }
    }
    hits.sort_by(rank_orderSimilarity);
    Ok(ScoredHitResult {
        scored_count: hits.len(),
        dropped_count: dropped,
        hits,
    })
}
