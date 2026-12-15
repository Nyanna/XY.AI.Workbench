use crate::d::loaded_encoder::LoadedEncoder;
use crate::a::model_id::ModelId;
use crate::a::queue_kind::QueueKind;
use crate::h::queue_registrations::QueueRegistrations;
use crate::g::registration::Registration;
use crate::a::resource_kind::ResourceKind;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::rig_subengine::RigSubengine;
use crate::f::subengine::Subengine;
use crate::i::subengine_core::SubengineCore;
use crate::b::subengine_error::SubengineError;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::cpu_rig::cpu_rig;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::load_encoder::load_encoder;
use std::clone::Clone;
use std::iter::Iterator;
use std::mem::drop;
use std::sync::Arc;
use std::vec::Vec;
use crate::a::queue_kind::QueueKind::Cpu;
use crate::a::resource_kind::ResourceKind::Encoder;

#[test]
fn encoders_are_owned_registered_and_replaced_in_place() {
    let enc = load_encoder();
    let base = Arc::strong_count(&enc);
    let r = cpu_rig();
    let (m1, m2) = (ModelId::new("m1"), ModelId::new("m2"));
    r.core.adopt_encoder(m1.clone(), enc.clone()).unwrap();
    assert!(Arc::ptr_eq(& r.core.encoder(& m1).unwrap(), & enc));
    assert!(r.core.encoder(& m2).is_none());
    assert!(r.regs.entries(QueueKind::Cpu).is_empty());
    r.core.activate().unwrap();
    r.core.adopt_encoder(m2.clone(), enc.clone()).unwrap();
    r.core.adopt_encoder(m1.clone(), enc.clone()).unwrap();
    let own = r.regs.entries_of(Cpu, Encoder);
    assert_eq!(
        own.iter().map(| x | x.model.clone().unwrap()).collect::< Vec < _ >> (), vec![m1
        .clone(), m2.clone()]
    );
    assert_eq!(r.regs.entries_of(QueueKind::Shared, ResourceKind::Encoder).len(), 2);
    assert!(Arc::strong_count(& enc) > base);
    drop(r);
    assert_eq!(Arc::strong_count(& enc), base);
}
