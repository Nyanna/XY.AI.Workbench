use crate::a::batch::Batch;
use crate::f::batch_runner::BatchRunner;
use crate::l::impl_cpu_context_score::b::cpu_score_result::CpuScoreResult;
use crate::l::impl_cpu_context_score::a::cpu_scored::CpuScored;
use crate::j::cpu_subengine::CpuSubengine;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::dim_cpu::DIMCpu;
use crate::b::exec_batch::ExecBatch;
use crate::a::index_id::IndexId;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::job_log::JobLog;
use crate::e::lane::Lane;
use crate::a::launch::Launch;
use crate::a::row_span::RowSpan;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::score_job::ScoreJob;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::temp_dir_cpu::TempDirCpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::assert_close_cpu_subengine::assert_closeCpuSubengine;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::attached_cpu::attachedCpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::cpu_lane_cpu::cpu_laneCpu;
use crate::m::cpu_runner::cpu_runner;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::job::job;
use crate::a::lock::lock;
use std::clone::Clone;
use std::iter::Iterator;
use std::ops::Index;
use std::option::Option::None;
use std::option::Option::Some;
use std::sync::Arc;
use std::sync::Mutex;
use std::thread;
use std::vec::Vec;

#[test]
fn runner_executes_the_whole_batch_synchronously_on_the_calling_thread() {
    let rows = vec![(1, vec![1.0; DIMCpu]), (2, vec![0.5; DIMCpu])];
    let (_dir, sub, id) = attachedCpu(&rows);
    let runner = cpu_runner::<ScoreJob>(Arc::clone(&sub));
    let log: JobLog = Arc::new(Mutex::new(Vec::new()));
    let mut batch = ExecBatch {
        tasks: vec![job(1, & id, & log, Some("k")), job(2, & id, & log, Some("k"))],
        spans: Vec::new(),
        batches: None,
    };
    let mut lane = cpu_laneCpu();
    assert_eq!(runner.run(& mut lane, & mut batch), Launch::Finished);
    assert!(batch.tasks.is_empty());
    let log = lock(&log);
    assert_eq!(log.iter().map(| (id, _, _) | * id).collect::< Vec < _ >> (), vec![1, 2]);
    for (_, thread_id, result) in log.iter() {
        assert_eq!(* thread_id, thread::current().id());
        let scored = &result.as_ref().unwrap().scored;
        assert_eq!(scored.len(), 2);
        assert_closeCpuSubengine(scored[0].score, DIMCpu as f64);
        assert_closeCpuSubengine(scored[1].score, DIMCpu as f64 * 0.5);
    }
}
