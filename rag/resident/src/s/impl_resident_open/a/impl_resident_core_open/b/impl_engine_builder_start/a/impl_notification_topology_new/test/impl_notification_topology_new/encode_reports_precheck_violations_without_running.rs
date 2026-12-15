use crate::a::access_error::AccessError;
use crate::c::access_region::AccessRegion;
use crate::k::cpu_context::CpuContext;
use crate::c::cpu_error::CpuError;
use crate::j::cpu_subengine::CpuSubengine;
use crate::a::d_type_d::DTypeD;
use crate::a::encoder_error::EncoderError;
use crate::e::lane::Lane;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::model_id::ModelId;
use crate::d::model_setup::ModelSetup;
use crate::d::tensor_ref::TensorRef;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::cpu_lane_cpu::cpu_laneCpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::e5_dir::e5_dir;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::setup_cpu::setupCpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::sub::sub;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::tensor_cpu::tensorCpu;
use std::clone::Clone;
use std::option::Option::Some;
use std::result::Result::Err;

#[test]
fn encode_reports_precheck_violations_without_running() {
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
    let input = tensorCpu(&[2, 1, 4], DTypeD::U32);
    let wrong_output = tensorCpu(&[1, 3], DTypeD::F16);
    let result = ctx.encode(&model, &input, &wrong_output, 1, 4);
    assert!(matches!(result, Err(CpuError::Encoder(EncoderError::Incompatible { .. }))));
    let mut untouched = vec![0u8; 6];
    wrong_output.region().read(0, &mut untouched).unwrap();
    assert_eq!(untouched, vec![0u8; 6]);
    assert!(
        matches!(ctx.encode(& ModelId::new("other"), & input, & wrong_output, 1, 4),
        Err(CpuError::UnknownModel(_)))
    );
}
