use crate::k::cpu_context::CpuContext;
use crate::c::cpu_error::CpuError;
use crate::j::cpu_subengine::CpuSubengine;
use crate::a::d_type_d::DTypeD;
use crate::e::lane::Lane;
use crate::d::lease_resource::LeaseResource;
use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::model_id::ModelId;
use crate::d::model_setup::ModelSetup;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::cpu_lane_cpu::cpu_laneCpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::e5_dir::e5_dir;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::setup_cpu::setupCpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::sub::sub;
use std::clone::Clone;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::ops::Index;
use std::option::Option::Some;
use std::sync::Arc;
use std::sync::Barrier;
use std::thread;
use std::vec::Vec;

#[test]
fn concurrent_first_access_loads_once() {
    let Some(dir) = e5_dir() else { return };
    let sub = sub();
    let model = ModelId::new("e5");
    sub.register_model(
        model.clone(),
        setupCpu(ModelDescriptor::e5_small_default(&dir, DTypeD::F16)),
        )
        .unwrap();
    let barrier = Arc::new(Barrier::new(6));
    let handles: Vec<_> = (0..6)
        .map(|_| {
            let (sub, model, barrier) = (
                Arc::clone(&sub),
                model.clone(),
                Arc::clone(&barrier),
            );
            thread::spawn(move || {
                barrier.wait();
                let lane = cpu_laneCpu();
                let lease = CpuContext::new(&sub, &lane).tokenizer(&model).unwrap();
                Arc::clone(lease.handle())
            })
        })
        .collect();
    let loaded: Vec<_> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    assert!(loaded.iter().all(| t | Arc::ptr_eq(t, & loaded[0])));
}
