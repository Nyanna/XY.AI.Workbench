use crate::a::d_type_d::DTypeD;
use crate::d::output_error::OutputError;
use crate::a::access_error::AccessError::Backend;
use crate::a::kernel_error::KernelError::UnknownKernel;
use crate::c::lane_error::LaneError::NoStreamBackend;
use crate::d::output_error::OutputError::InvalidResult;
use crate::d::output_error::OutputError::Kernel;
use crate::d::output_error::OutputError::Lane;
use crate::d::output_error::OutputError::Memory;
use crate::d::output_error::OutputError::PoolNorm;
use crate::d::output_error::OutputError::SlotTooSmall;
use crate::a::pool_norm_error::PoolNormError::ZeroDimension;
use std::convert::From;
use std::convert::Into;
use std::string::ToString;

#[test]
fn error_display_and_conversions() {
    assert_eq!(
        OutputError::Incompatible(DTypeD::U8).to_string(),
        "inkompatibel: Output-Datentyp U8"
    );
    let all = [
        Memory(Backend("x".into())),
        PoolNorm(ZeroDimension),
        InvalidResult("bad".into()),
        SlotTooSmall {
            required: 8,
            available: 4,
        },
        Kernel(UnknownKernel("k".into())),
        Lane(NoStreamBackend),
    ];
    for e in &all {
        assert!(! e.to_string().is_empty());
    }
    let s = all[3].to_string();
    assert!(s.contains('8') && s.contains('4'));
    assert!(std::error::Error::source(& all[0]).is_some());
    assert!(std::error::Error::source(& all[2]).is_none());
    assert_eq!(
        OutputError::from(Backend("x".into())),
        Memory(Backend("x".into()))
    );
    assert_eq!(
        OutputError::from(ZeroDimension),
        PoolNorm(ZeroDimension)
    );
}
