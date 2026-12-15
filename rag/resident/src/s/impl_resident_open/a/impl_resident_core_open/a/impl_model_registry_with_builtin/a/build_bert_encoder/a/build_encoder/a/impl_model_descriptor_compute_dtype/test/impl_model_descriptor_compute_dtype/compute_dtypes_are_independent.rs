use crate::b::compute_d_types::ComputeDTypes;
use crate::a::d_type::DType;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::device_kind::DeviceKind as DeviceClass;

#[test]
fn compute_dtypes_are_independent() {
    let mut d = ModelDescriptor::e5_small_repo_default(DType::U8);
    d.compute_dtypes = ComputeDTypes {
        cpu: DType::F32,
        gpu: DType::F16,
    };
    assert_eq!(d.compute_dtype(DeviceClass::CpuKind), DType::F32);
    assert_eq!(d.compute_dtype(DeviceClass::GpuKind), DType::F16);
    assert_eq!(d.storage_dtype, DType::U8);
}
