use crate::f::allocator::Allocator;
use crate::g::allocator_set::AllocatorSet;
use crate::a::arena_kind::ArenaKind;
use crate::f::batch_runner::BatchRunner;
use crate::e::bookkeeping::Bookkeeping;
use crate::e::cuda_backend::CudaBackend;
use crate::a::d_type::DTypeD;
use crate::a::device_class::DeviceClass;
use crate::b::device_counters::DeviceCounters;
use crate::a::device_handle::DeviceHandle;
use crate::a::device_kind::DeviceKind;
use crate::r::impl_resident_stats::b::device_stats::DeviceStats;
use crate::l::engine_step::EngineStep;
use crate::a::entry_id::EntryId;
use crate::d::event::Event;
use crate::b::event_error::EventError;
use crate::b::exec_batch::ExecBatch;
use crate::p::gpu_score_runner::GpuScoreRunner;
use crate::h::gpu_workspace::GpuWorkspace;
use crate::e::lane::Lane;
use crate::c::lane_error::LaneError;
use crate::a::launch::Launch;
use crate::r::impl_resident_stats::a::op_class::OpClass;
use crate::a::operation_kind::OperationKind;
use crate::e::pending_score::PendingScore;
use crate::d::ram_data::RamData;
use crate::b::region_handle::RegionHandle;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::score_rig::ScoreRig;
use crate::a::scoring::Scoring;
use crate::n::step_closer::StepCloser;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::a::task_error::TaskError;
use crate::a::task_id::TaskId;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::exec_batch_fn::exec_batch;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::gpu_lane_gpu_lane::gpu_laneGpuLane;
use crate::a::lock::lock;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::score_rig_fn::score_rig;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::similarity_step_of::similarity_step_of;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::task_output::task_output;
use std::clone::Clone;
use std::convert::Into;
use std::fs;
use std::iter::Iterator;
use std::ops::Deref;
use std::ops::Index;
use std::option::Option::None;
use std::result::Result::Err;
use std::vec::Vec;
use crate::a::arena_kind::ArenaKind::Workspace;
use crate::a::device_handle::DeviceHandle::GpuHandle;
use crate::a::scoring::Scoring::Cosine;
use crate::a::scoring::Scoring::DotProduct;
use std::fs::remove_dir_all;

#[test]
fn an_event_error_fails_every_task_and_releases_the_workspace() {
    let rig = score_rig("gpu-score-event-error", 10, DTypeD::F16);
    let query = rig.entries[0].1.clone();
    let (first, first_task) = similarity_step_of(Cosine, &query, 1);
    let (second, second_task) = similarity_step_of(DotProduct, &query, 2);
    let (_backend, mut lane) = gpu_laneGpuLane();
    let mut batch = exec_batch(vec![first, second], None);
    let launched = rig.runner.run(&mut lane, &mut batch);
    assert_eq!(launched, Launch::Pending, "{:?}", first_task.result());
    let regions: Vec<_> = lock(&rig.runner.pending)
        .values()
        .map(|pending| pending.region)
        .collect();
    assert_eq!(regions.len(), 2);
    lane.record_event().unwrap().wait().unwrap();
    let failure = EventError {
        device: GpuHandle(0),
        cause: "device lost".into(),
    };
    rig.runner.collect(&mut lane, batch, Err(failure));
    for task in [&first_task, &second_task] {
        assert_eq!(
            task_output(task), Err(ResidentTaskError::Op { kind :
            OperationKind::Similarity, device : DeviceKind::GpuKind, reason : "device lost"
            .into(), })
        );
    }
    let allocator = rig.workspace.allocators.allocator(Workspace).unwrap();
    for region in &regions {
        assert!(! allocator.bookkeeping.is_live(region), "the region is released");
    }
    assert!(rig.runner.closer.counters.snapshot().ops.is_empty());
    assert!(lock(& rig.runner.pending).is_empty());
    assert_eq!(* lock(& rig.runner.in_flight), 0);
    let _ = remove_dir_all(&rig.dir);
}
