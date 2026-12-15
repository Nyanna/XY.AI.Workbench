use crate::k::cpu_context::CpuContext;
use crate::c::cpu_error::CpuError;
use crate::j::cpu_subengine::CpuSubengine;
use crate::a::d_type_d::DTypeD;
use crate::e::lane::Lane;
use crate::d::lease_resource::LeaseResource;
use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::lowercaser::Lowercaser;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::model_id::ModelId;
use crate::d::model_setup::ModelSetup;
use crate::b::normalization_params::NormalizationParams;
use crate::b::resolved_normalization::ResolvedNormalization;
use crate::a::resource_kind::ResourceKind;
use crate::f::subengine::Subengine;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::cpu_lane_cpu::cpu_laneCpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::e5_dir::e5_dir;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::setup_cpu::setupCpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::sub::sub;
use std::clone::Clone;
use std::default::Default;
use std::mem::drop;
use std::ops::Add;
use std::option::Option::None;
use std::option::Option::Some;
use std::string::ToString;
use std::sync::Arc;
use std::time::Duration;
use std::time::Instant;

#[test]
fn tokenizer_loads_lazily_once_and_is_evicted_after_the_ram_ttl() {
    let Some(dir) = e5_dir() else { return };
    let sub = sub();
    let model = ModelId::new("e5");
    let mut model_setup = setupCpu(ModelDescriptor::e5_small_default(&dir, DTypeD::F16));
    model_setup.normalization = NormalizationParams {
        lowercase: true,
        ..NormalizationParams::default()
    };
    model_setup.external_normalizer = Some(Arc::new(Lowercaser));
    sub.register_model(model.clone(), model_setup).unwrap();
    let lane = cpu_laneCpu();
    let ctx = CpuContext::new(&sub, &lane);
    assert!(! sub.is_loaded(ResourceKind::Tokenizer, Some(& model)));
    let lease = ctx.tokenizer(&model).unwrap();
    assert!(lease.handle().normalization().lowercase == false);
    assert!(lease.handle().max_seq_len() > 0);
    let first = Arc::clone(lease.handle());
    lease.release(Instant::now());
    assert!(sub.is_loaded(ResourceKind::Tokenizer, Some(& model)));
    assert!(sub.is_loaded(ResourceKind::Tokenizer, None));
    assert!(sub.is_loaded(ResourceKind::Normalizer, Some(& model)));
    assert!(! sub.is_loaded(ResourceKind::Encoder, Some(& model)));
    assert!(Arc::ptr_eq(& first, ctx.tokenizer(& model).unwrap().handle()));
    let base = Instant::now();
    assert!(sub.evict_expired(base + Duration::from_secs(10)).is_empty());
    drop(first);
    let evicted = sub.evict_expired(base + Duration::from_secs(31));
    assert_eq!(evicted, vec!["tok:e5".to_string()]);
    assert!(! sub.is_loaded(ResourceKind::Tokenizer, Some(& model)));
    assert!(! sub.is_loaded(ResourceKind::Normalizer, None));
    ctx.tokenizer(&model).unwrap();
    assert!(sub.is_loaded(ResourceKind::Normalizer, Some(& model)));
}
