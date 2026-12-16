use crate::a::compute_error::ComputeError;
use std::convert::Into;
use std::string::ToString;

#[test]
fn error_display_is_nonemptyBatch() {
    let errs = [
        ComputeError::Mismatch("m".into()),
        ComputeError::Overflow,
        ComputeError::GpuUnavailable("g".into()),
        ComputeError::Backend("b".into()),
    ];
    for e in errs {
        assert!(! e.to_string().is_empty());
        let _: &dyn std::error::Error = &e;
    }
}
