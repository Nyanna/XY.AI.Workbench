use crate::a::compute_error::ComputeError;
use std::convert::Into;
use std::string::ToString;
use crate::a::compute_error::ComputeError::Backend;
use crate::a::compute_error::ComputeError::GpuUnavailable;
use crate::a::compute_error::ComputeError::Mismatch;
use crate::a::compute_error::ComputeError::Overflow;
use std::error::Error;

#[test]
fn error_display_is_nonemptyBatch() {
    let errs = [
        Mismatch("m".into()),
        Overflow,
        GpuUnavailable("g".into()),
        Backend("b".into()),
    ];
    for e in errs {
        assert!(! e.to_string().is_empty());
        let _: &dyn Error = &e;
    }
}
