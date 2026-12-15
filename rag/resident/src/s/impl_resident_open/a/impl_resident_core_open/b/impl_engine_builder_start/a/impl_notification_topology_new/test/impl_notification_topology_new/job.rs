use crate::a::batch_key::BatchKey;
use crate::l::impl_cpu_context_score::b::cpu_score_result::CpuScoreResult;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::dim_cpu::DIMCpu;
use crate::a::entry_id::EntryId;
use crate::a::index_id::IndexId;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::job_log::JobLog;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::score_job::ScoreJob;
use std::clone::Clone;
use std::option::Option;
use std::string::ToString;
use std::sync::Arc;

pub(crate) fn job(id: u32, index: &IndexId, log: &JobLog, key: Option<&str>) -> ScoreJob {
    ScoreJob {
        id,
        index: index.clone(),
        query: vec![1.0; DIMCpu],
        entries: vec![EntryId(1), EntryId(2)],
        key: key.map(|k| BatchKey(k.to_string())),
        log: Arc::clone(log),
    }
}
