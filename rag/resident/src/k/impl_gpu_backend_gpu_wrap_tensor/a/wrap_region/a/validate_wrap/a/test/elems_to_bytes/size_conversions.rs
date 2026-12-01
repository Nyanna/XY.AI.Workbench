use crate::a::adapter_error::AdapterError;
use crate::a::d_type::DType;
use crate::c::bytes_to_elems::bytes_to_elems;
use crate::k::impl_gpu_backend_gpu_wrap_tensor::a::wrap_region::a::validate_wrap::a::elems_to_bytes::elems_to_bytes;
use std::result::Result::Err;
use std::result::Result::Ok;

#[test]
fn size_conversions() {
    assert_eq!(elems_to_bytes(DType::F32, 3), Ok(12));
    assert_eq!(elems_to_bytes(DType::U8, 7), Ok(7));
    assert_eq!(elems_to_bytes(DType::I64, 0), Ok(0));
    assert_eq!(elems_to_bytes(DType::I64, u64::MAX), Err(AdapterError::Overflow));
    assert_eq!(elems_to_bytes(DType::U8, u64::MAX), Ok(u64::MAX));
    assert_eq!(bytes_to_elems(DType::F16, 0), Ok(0));
    assert_eq!(bytes_to_elems(DType::F32, 12), Ok(3));
    assert_eq!(
        bytes_to_elems(DType::F32, 10), Err(AdapterError::NotElementMultiple { bytes :
        10, elem_size : 4 })
    );
}
