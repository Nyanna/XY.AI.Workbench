use crate::a::batch_key::BatchKey;
use crate::l::impl_cpu_context_score::b::cpu_score_result::CpuScoreResult;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::b::impl_cpu_subengine_config_new::tests::dim_cpu::DIMCpu;
use crate::a::entry_id::EntryId;
use crate::a::index_id::IndexId;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::b::impl_cpu_subengine_config_new::tests::job_log::JobLog;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::b::impl_cpu_subengine_config_new::tests::score_job::ScoreJob;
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
