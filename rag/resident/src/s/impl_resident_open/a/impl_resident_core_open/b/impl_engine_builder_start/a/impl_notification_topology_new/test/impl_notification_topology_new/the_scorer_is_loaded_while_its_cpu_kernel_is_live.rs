use crate::b::compute_path::ComputePath;
use crate::j::cpu_subengine::CpuSubengine;
use crate::d::kernel_enum::Kernel;
use crate::a::model_id::ModelId;
use crate::a::resource_kind::ResourceKind;
use crate::f::subengine::Subengine;
use crate::i::subengine_core::SubengineCore;
use crate::b::subengine_error::SubengineError;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::score_path::score_path;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::sub::sub;
use std::mem::drop;
use std::ops::Add;
use std::option::Option::None;
use std::string::ToString;
use std::time::Duration;
use std::time::Instant;

#[test]
fn the_scorer_is_loaded_while_its_cpu_kernel_is_live() {
    let sub = sub();
    assert!(! sub.is_loaded(ResourceKind::Scorer, None));
    let kernel = sub.core().kernel(&score_path()).unwrap();
    assert!(sub.is_loaded(ResourceKind::Scorer, None));
    drop(kernel);
    let far = Instant::now() + Duration::from_secs(3600);
    assert_eq!(sub.evict_expired(far), vec!["kernel:score_dot:F32".to_string()]);
    assert!(! sub.is_loaded(ResourceKind::Scorer, None));
}
