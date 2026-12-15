use crate::j::impl_allocator_allocate::a::impl_bookkeeping_allocate::a::impl_generation_initial::tests::all_dtypes::ALL_DTYPES;
use crate::a::adapter_error::AdapterError;
use crate::a::d_type_d::DTypeD;
use crate::c::bytes_to_elems::bytes_to_elems;
use crate::e::wrap_region::a::validate_wrap::a::elems_to_bytes::elems_to_bytes;
use std::result::Result::Ok;

#[test]
fn size_conversions_are_inverse() {
    for d in ALL_DTYPES {
        for elems in [0u64, 1, 2, 17, 1 << 40] {
            let bytes = elems_to_bytes(d, elems).unwrap();
            assert_eq!(bytes_to_elems(d, bytes), Ok(elems));
        }
    }
}
