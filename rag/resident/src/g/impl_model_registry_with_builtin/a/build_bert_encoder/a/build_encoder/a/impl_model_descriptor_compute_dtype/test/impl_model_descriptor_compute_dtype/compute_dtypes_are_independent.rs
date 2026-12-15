use crate::b::compute_d_types::ComputeDTypes;
use crate::a::d_type_d::DTypeD;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::device_kind::DeviceKind as DeviceClass;

#[test]
fn compute_dtypes_are_independent() {
    let mut d = ModelDescriptor::e5_small_repo_default(DTypeD::U8);
    d.compute_dtypes = ComputeDTypes {
        cpu: DTypeD::F32,
        gpu: DTypeD::F16,
    };
    assert_eq!(d.compute_dtype(DeviceClass::CpuKind), DTypeD::F32);
    assert_eq!(d.compute_dtype(DeviceClass::GpuKind), DTypeD::F16);
    assert_eq!(d.storage_dtype, DTypeD::U8);
}
