use crate::a::access_error::AccessError;
use crate::c::access_region::AccessRegion;
use crate::f::allocator::Allocator;
use crate::g::allocator_set::AllocatorSet;
use crate::a::arena_kind::ArenaKind;
use crate::e::bookkeeping::Bookkeeping;
use crate::g::chain_input::ChainInput;
use crate::e::device_result::DeviceResult;
use crate::l::engine_step::EngineStep;
use crate::q::gpu_device_manager::GpuDeviceManager;
use crate::p::gpu_subengine::GpuSubengine;
use crate::h::gpu_workspace::GpuWorkspace;
use crate::b::index_write_request::IndexWriteRequest;
use crate::a::operation_kind::OperationKind;
use crate::d::ram_data::RamData;
use crate::b::region_handle::RegionHandle;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::a::task_id::TaskId;
use crate::s::impl_batch_runner_for_gpu_encode_runner::b::device_rows_step::device_rows_step::device_rows_step;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::device_step::device_step;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::embed_task::embed_task;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::gpu_arena_subengine::gpu_arena_subengine;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_workspace_for::gpu_workspace_for;
use std::clone::Clone;
use std::iter::Iterator;
use std::ops::Fn;
use std::option::Option::None;
use std::option::Option::Some;
use std::vec::Vec;
use crate::a::arena_kind::ArenaKind::Workspace;
use crate::a::operation_kind::OperationKind::L2Normalization;
use crate::a::operation_kind::OperationKind::Pooling;
use crate::d::ram_data::RamData::Floats;
use crate::f::step_output::StepOutput::Device;
use crate::f::step_output::StepOutput::Ram;
use crate::g::chain_input::ChainInput::Data;

#[test]
fn device_rows_pass_on_or_are_read_and_released() {
    let (_manager, sub) = gpu_arena_subengine(false);
    let workspace = gpu_workspace_for(&sub).unwrap();
    let rows = vec![3.0f32, 4.0, 0.0, 0.0, 0.0, 0.0, 0.0, 2.0];
    let bytes: Vec<u8> = rows.iter().flat_map(|v| v.to_le_bytes()).collect();
    let data = embed_task(&["a", "b"], None);
    let live = |handle| workspace.allocators.allocator(Workspace).unwrap().bookkeeping.is_live(&handle);
    let staged = || {
        let handle = workspace.allocate_rows(2, 4).unwrap();
        workspace.region.write(handle.offset() as usize, &bytes).unwrap();
        workspace.device_result(handle, 2, 4).unwrap()
    };

    let kept = staged();
    let input = Data(Device(kept.clone()));
    let (step, _task) = device_step(&data, TaskId(1), L2Normalization, input, false);
    match device_rows_step(&step, 4, Some(&workspace)).unwrap() {
        Device(output) => assert_eq!(output.handle, kept.handle),
        other => panic!("the rows must stay on the device: {other:?}"),
    }
    assert!(live(kept.handle));

    let input = Data(Device(kept.clone()));
    let (step, _task) = device_step(&data, TaskId(2), Pooling, input, true);
    match device_rows_step(&step, 4, Some(&workspace)).unwrap() {
        Ram(Floats(values)) => assert_eq!(values, rows),
        other => panic!("the rows must be materialized: {other:?}"),
    }
    assert!(!live(kept.handle), "the materializing step releases the region");

    let normalized = staged();
    let input = Data(Device(normalized.clone()));
    let (step, _task) = device_step(&data, TaskId(3), L2Normalization, input, true);
    match device_rows_step(&step, 4, Some(&workspace)).unwrap() {
        Ram(Floats(values)) => {
            assert_eq!(values, vec![0.6, 0.8, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0])
        }
        other => panic!("the rows must be materialized: {other:?}"),
    }
    assert!(!live(normalized.handle));
}
