use crate::l::impl_cpu_context_score::a::cpu_score_request::CpuScoreRequest;
use crate::a::entry_id::EntryId;
use crate::a::index_id::IndexId;
use crate::a::metric::Metric;

pub(crate) fn requestCpu<'a>(
    id: &'a IndexId,
    metric: Metric,
    query: &'a [f32],
    entries: &'a [EntryId],
) -> CpuScoreRequest<'a> {
    CpuScoreRequest {
        index: id,
        metric,
        query,
        entries,
    }
}
