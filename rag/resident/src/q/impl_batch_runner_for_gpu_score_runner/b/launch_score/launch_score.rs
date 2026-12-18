use crate::a::access_error::AccessError;
use crate::c::access_region::AccessRegion;
use crate::f::active_calibration::ActiveCalibration;
use crate::e::calibration_record::CalibrationRecord;
use crate::a::calibration_status::CalibrationStatus;
use crate::a::d_type_d::DTypeD;
use crate::a::device_class::DeviceClass;
use crate::l::engine_step::EngineStep;
use crate::q::impl_batch_runner_for_gpu_score_runner::b::launch_score::a::enqueued_score::EnqueuedScore;
use crate::a::entry_id::EntryId;
use crate::d::event::Event;
use crate::b::gpu_dtypes::GPU_DTYPES;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::h::gpu_score_calibration::GpuScoreCalibration;
use crate::p::gpu_score_runner::GpuScoreRunner;
use crate::k::gpu_services::GpuServices;
use crate::h::gpu_workspace::GpuWorkspace;
use crate::b::hit_result::HitResult;
use crate::d::index::Index;
use crate::a::index_id::IndexId;
use crate::o::index_memory::IndexMemory;
use crate::g::index_store::IndexStore;
use crate::l::inner_state::InnerState;
use crate::a::kernel_params::KernelParams;
use crate::g::kernel_register::KernelRegister;
use crate::e::lane::Lane;
use crate::b::norm_cache::NormCache;
use crate::e::pending_score::PendingScore;
use crate::a::precision::Precision;
use crate::c::precision_profile::PrecisionProfile;
use crate::a::profile_selector::ProfileSelector;
use crate::b::region_handle::RegionHandle;
use crate::d::residency_directory::ResidencyDirectory;
use crate::c::resident_reconcile::ResidentReconcile;
use crate::q::impl_batch_runner_for_gpu_score_runner::b::launch_score::a::resident_ring::ResidentRing;
use crate::m::resident_step::ResidentStep;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::g::resource_calibration::ResourceCalibration;
use crate::b::ring_entry::RingEntry;
use crate::q::impl_batch_runner_for_gpu_score_runner::a::score_launch::ScoreLaunch;
use crate::q::impl_batch_runner_for_gpu_score_runner::b::launch_score::a::score_layout::ScoreLayout;
use crate::c::scored_hit_result::ScoredHitResult;
use crate::a::selection_error::SelectionError;
use crate::e::similarity_params::SimilarityParams;
use crate::f::similarity_request::SimilarityRequest;
use crate::a::source_error_similarity::SourceErrorSimilarity;
use crate::a::stamp::Stamp;
use crate::n::step_closer::StepCloser;
use crate::a::vram_table::VramTable;
use crate::l::dense_dot_for_dim::dense_dot_for_dim::dense_dot_for_dim;
use crate::a::lock::lock;
use crate::c::op_error::op_error;
use crate::a::panic_reason::panic_reason;
use crate::q::impl_batch_runner_for_gpu_score_runner::b::launch_score::a::prepare_mirror::prepare_mirror;
use crate::q::impl_batch_runner_for_gpu_score_runner::b::launch_score::a::scoring_dtype::scoring_dtype;
use crate::n::similarity_request_fn::similarity_request_fn::similarity_request;
use crate::d::supports_dense_profile::supports_dense_profile;
use crate::a::operation_kind::OperationKind::Similarity;
use crate::d::scope::Scope::All;
use crate::q::impl_batch_runner_for_gpu_score_runner::a::score_launch::ScoreLaunch::InFlight;
use crate::q::impl_batch_runner_for_gpu_score_runner::a::score_launch::ScoreLaunch::Settled;
use crate::a::scoring::Scoring::DotProduct;
use crate::b::similarity_error::SimilarityError::EmptyQueryVector;
use crate::b::similarity_error::SimilarityError::Source;
use log::debug;
use std::cmp::PartialEq;
use std::convert::AsRef;
use std::convert::TryFrom;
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
use std::vec::Vec;
use std::sync::Arc;
/// Starts a Similarity step: the entries are made resident, the query is scored against every
/// resident slot on `lane`. Contract errors are those of the CPU reference.
pub(crate) fn launch_score(
    runner: &GpuScoreRunner,
    lane: &mut Lane,
    step: &ResidentStep,
) -> Result<ScoreLaunch, ResidentTaskError> {
    let device = runner.closer.device;
    let fail = |reason: String| op_error(device, Similarity, reason);
    let request = similarity_request(step, device, &runner.store.id())?;
    let (query, params) = (request.query, request.params);
    if query.is_empty() {
        return Err(fail(EmptyQueryVector { query: 0 }.to_string()));
    }
    let source = |reason: String| {
        fail(Source(SourceErrorSimilarity(reason)).to_string())
    };
    if params.index != runner.store.id() {
        return Err(
            source(format!("index {} is not index {}", params.index, runner.store.id())),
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
    let index = Arc::clone(&runner.store);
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
    if runner.require_complete
        && (ring.dropped != 0 || ring.entries.iter().any(|entry| entry.stale))
    {
        return Err(
            fail(format!("incomplete index residency: {} missing rows", ring.dropped)),
        );
    }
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
/// Writes the slot ring and the query into a workspace region and launches `dense_dot` over the
/// ring on `lane`. The region is released again if anything fails.
pub(crate) fn enqueue_score(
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
/// Slots of the entries of `stamps` (the RAM index) in the mirror of `gpu`; an entry the mirror
/// does not hold counts as dropped, an entry whose slot holds an older stamp is marked stale.
pub(crate) fn resident_ring(
    gpu: &GpuManager,
    stamps: &[(EntryId, Stamp)],
) -> ResidentRing {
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
