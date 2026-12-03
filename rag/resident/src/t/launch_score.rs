use crate::a::lock::lock;
use crate::a::operation_kind::OperationKind;
use crate::a::scoring::Scoring;
use crate::b::gpu_dtypes::GPU_DTYPES;
use crate::b::similarity_error::SimilarityError;
use crate::a::source_error_similarity::SourceErrorSimilarity;
use crate::c::scored_hit_result::ScoredHitResult;
use crate::d::scope::Scope;
use crate::e::lane::Lane;
use crate::t::enqueue_score::enqueue_score;
use crate::t::gpu_score_runner::GpuScoreRunner;
use crate::t::op_error::op_error;
use crate::t::panic_reason::panic_reason;
use crate::t::pending_score::PendingScore;
use crate::t::prepare_mirror::prepare_mirror;
use crate::t::resident_engine_types::ResidentStep;
use crate::t::resident_ring::resident_ring;
use crate::t::resident_task_error::ResidentTaskError;
use crate::t::score_launch::ScoreLaunch;
use crate::t::scoring_dtype::scoring_dtype;
use crate::t::similarity_request::similarity_request;
use std::panic::AssertUnwindSafe;
use std::panic::catch_unwind;

/// Starts a Similarity step: the entries are made resident, the query is scored against every
/// resident slot on `lane`. Contract errors are those of the CPU reference.
pub(crate) fn launch_score(
    runner: &GpuScoreRunner,
    lane: &mut Lane,
    step: &ResidentStep,
) -> Result<ScoreLaunch, ResidentTaskError> {
    let device = runner.closer.device;
    let fail = |reason: String| op_error(device, OperationKind::Similarity, reason);
    let request = similarity_request(step, device, &runner.store.id)?;
    let (query, params) = (request.query, request.params);
    if query.is_empty() {
        return Err(fail(SimilarityError::EmptyQueryVector { query: 0 }.to_string()));
    }
    let source = |reason: String| {
        fail(SimilarityError::Source(SourceErrorSimilarity(reason)).to_string())
    };
    if params.index != runner.store.id {
        return Err(
            source(format!("index {} is not index {}", params.index, runner.store.id)),
        );
    }
    if params.scope != Scope::All {
        return Err(source(format!("scope {:?} is not supported", params.scope)));
    }
    if query.len() != runner.dimension {
        return Ok(ScoreLaunch::Settled(ScoredHitResult {
            scored_count: 0,
            dropped_count: 0,
            hits: Vec::new(),
        }));
    }
    let index = runner.store.index();
    let storage = index.dtype();
    let dtype = scoring_dtype(&runner.selector, &runner.profiles, params.precision, storage);
    if !GPU_DTYPES.contains(&dtype) {
        return Err(fail(format!("no scoring kernel reads {dtype:?} documents")));
    }
    let mut in_flight = lock(&runner.in_flight);
    prepare_mirror(runner, *in_flight == 0).map_err(&fail)?;
    let ring = resident_ring(&runner.memory.gpu, &index.stamps());
    if ring.entries.is_empty() {
        return Ok(ScoreLaunch::Settled(ScoredHitResult {
            scored_count: 0,
            dropped_count: ring.dropped,
            hits: Vec::new(),
        }));
    }
    let document_norms = if params.scoring == Scoring::DotProduct {
        Vec::new()
    } else {
        runner.norms.squared_norms(&*index, storage, &ring.entries).map_err(&fail)?
    };
    let table = runner
        .memory
        .gpu
        .sync_to_vram(lane)
        .map_err(|e| fail(format!("segment table: {e}")))?;
    let enqueued = catch_unwind(AssertUnwindSafe(|| {
            enqueue_score(runner, lane, query, &ring.entries, table, dtype)
        }))
        .unwrap_or_else(|payload| Err(panic_reason(payload.as_ref())))
        .map_err(&fail)?;
    *in_flight += 1;
    Ok(
        ScoreLaunch::InFlight(PendingScore {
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
