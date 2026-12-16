use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::buffer::Buffer;
use crate::a::driver_launcher_driver::DriverLauncherDriver;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::foreign_stream::ForeignStream;
use crate::f::gpu_launcher::GpuLauncher;
use crate::e::lane::Lane;
use crate::b::lane_config::LaneConfig;
use crate::a::launch_config::LaunchConfig;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::rig_driver::RigDriver;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::assert_rejected::assert_rejected;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::config_driver::configDriver;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::params_driver::paramsDriver;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::rig_driver_fn::rigDriver;
use crate::a::device_handle::DeviceHandle::Gpu;
use crate::a::lane_kind::LaneKind::Query;
use std::boxed::Box;
use std::option::Option::Some;

#[test]
fn streams_of_other_bindings_are_rejected() {
    let rig = rigDriver();
    let lane = Lane::new(
        LaneConfig::preset(Query, Gpu(0)),
        Some(Box::new(ForeignStream)),
    );
    let result = DriverLauncherDriver
        .launch(&rig.function, &lane, &configDriver(), &paramsDriver(rig.buffer.ptr as u64, 1, 0));
    assert_rejected(&rig, result);
}
