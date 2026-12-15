use crate::k::cpu_context::CpuContext;
use crate::c::cpu_error::CpuError;
use crate::d::cpu_kernel_register::CpuKernelRegister;
use crate::j::cpu_subengine::CpuSubengine;
use crate::a::d_type_d::DTypeD;
use crate::a::kernel_error::KernelError;
use crate::e::lane::Lane;
use crate::d::lease_resource::LeaseResource;
use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::model_id::ModelId;
use crate::d::model_setup::ModelSetup;
use crate::a::resource_kind::ResourceKind;
use crate::f::subengine::Subengine;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::cpu_lane_cpu::cpu_laneCpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::e5_dir::e5_dir;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::setup_cpu::setupCpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::sub::sub;
use std::clone::Clone;
use std::mem::drop;
use std::ops::Add;
use std::option::Option::Some;
use std::string::ToString;
use std::time::Duration;
use std::time::Instant;

#[test]
fn live_leases_and_kernels_in_use_are_not_evicted() {
    let Some(dir) = e5_dir() else { return };
    let sub = sub();
    let model = ModelId::new("e5");
    sub.register_model(
        model.clone(),
        setupCpu(ModelDescriptor::e5_small_default(&dir, DTypeD::F16)),
        )
        .unwrap();
    let lane = cpu_laneCpu();
    let ctx = CpuContext::new(&sub, &lane);
    let lease = ctx.tokenizer(&model).unwrap();
    let kernel = sub
        .kernels()
        .request_at("score_dot", DTypeD::F32, Instant::now())
        .unwrap();
    let released = sub
        .kernels()
        .request_at("score_negl2", DTypeD::F32, Instant::now())
        .unwrap();
    drop(released);
    let far = Instant::now() + Duration::from_secs(3600);
    assert_eq!(sub.evict_expired(far), vec!["kernel:score_negl2:F32".to_string()]);
    assert!(sub.is_loaded(ResourceKind::Tokenizer, Some(& model)));
    drop((lease, kernel));
    let mut evicted = sub.evict_expired(far);
    evicted.sort();
    assert_eq!(evicted, vec!["kernel:score_dot:F32".to_string(), "tok:e5".to_string()]);
}
