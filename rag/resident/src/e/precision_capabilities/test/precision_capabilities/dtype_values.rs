use crate::e::precision_capabilities::precision_capabilities::tests::all_supported::ALLSupported;
use crate::a::d_type_d::DTypeD;
use crate::a::device_kind::DeviceKind;
use crate::e::precision_capabilities::precision_capabilities::tests::kinds::KINDS;
use crate::a::name::Name;
use crate::e::precision_capabilities::a::dtype_value::dtype_value;
use crate::c::fp16::fp16;
use crate::c::fp32_fn::fp32;
use crate::c::has_scoring_kernel::has_scoring_kernel;
use crate::b::scoring_dtypes::scoring_dtypes;
use std::option::Option::Some;

#[test]
fn dtype_values() {
    assert_eq!(dtype_value(DTypeD::F32), Some(crate::c::fp32_fn::fp32()));
    assert_eq!(dtype_value(DTypeD::F16), Some(crate::c::fp16::fp16()));
    for d in [DTypeD::BF16, DTypeD::U8, DTypeD::U32, DTypeD::I64] {
        assert!(dtype_value(d).is_none());
    }
    for k in KINDS {
        for d in ALLSupported {
            if scoring_dtypes(k).contains(&d) {
                assert!(dtype_value(d).is_some());
            }
            if dtype_value(d).is_none() {
                assert!(!has_scoring_kernel(k, d));
            }
        }
    }
}
