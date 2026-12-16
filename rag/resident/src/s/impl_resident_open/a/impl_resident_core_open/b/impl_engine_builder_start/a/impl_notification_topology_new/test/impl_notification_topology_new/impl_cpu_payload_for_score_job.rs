use crate::k::cpu_context::CpuContext;
use crate::c::cpu_error::CpuError;
use crate::l::cpu_payload::CpuPayload;
use crate::l::impl_cpu_context_score::a::cpu_score_request::CpuScoreRequest;
use crate::l::impl_cpu_context_score::b::cpu_score_result::CpuScoreResult;
use crate::a::entry_id::EntryId;
use crate::b::exec_batch::ExecBatch;
use crate::a::index_id::IndexId;
use crate::a::metric::Metric;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::score_job::ScoreJob;
use crate::a::lock::lock;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::request_cpu::requestCpu;
use std::string::ToString;
use std::thread;

impl CpuPayload for ScoreJob {
    fn execute_batch(batch: ExecBatch<Self>, ctx: &CpuContext<'_>) {
        for job in batch.tasks {
            let result = ctx
                .score(&requestCpu(&job.index, Metric::Dot, &job.query, &job.entries))
                .map_err(|e| e.to_string());
            lock(&job.log).push((job.id, thread::current().id(), result));
        }
    }
}
