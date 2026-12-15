use crate::c::capability_set::CapabilitySet;
use crate::a::execution_environment::ExecutionEnvironment;
use crate::a::model_id::ModelId;
use crate::a::queue_kind::QueueKind;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::rig_subengine::RigSubengine;
use crate::f::subengine::Subengine;
use crate::i::subengine_core::SubengineCore;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::test_factory::TestFactory;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::gpu_rig_fn::gpu_rig;
use std::cmp::PartialOrd;
use std::option::Option::None;
use std::sync::atomic::Ordering;
use std::thread;
use std::time::Duration;
use crate::a::execution_environment::ExecutionEnvironment::Any;
use crate::a::resource_kind::ResourceKind::Index;
use std::sync::atomic::Ordering::SeqCst;
use std::thread::scope;
use std::thread::sleep;
use std::time::Instant;

#[test]
fn state_queries_do_not_wait_for_activation() {
    let r = gpu_rig();
    r.factory.delay_ms.store(150, SeqCst);
    scope(|s| {
        s.spawn(|| r.core.activate().unwrap());
        sleep(Duration::from_millis(40));
        let started = Instant::now();
        r.core
            .announce(
                &ResourceRequirements::new(
                    Index,
                    Any,
                ),
            );
        assert!(! r.core.is_loaded(ResourceKind::Index, None));
        assert!(! r.core.is_active());
        let _ = r.core.capabilities();
        let _ = r.core.offers();
        assert!(started.elapsed() < Duration::from_millis(100));
    });
    assert!(r.core.is_active());
}
