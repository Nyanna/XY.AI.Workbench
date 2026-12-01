use crate::e::measure_error::MeasureError;
use crate::a::probe_error::ProbeError;
#[cfg(test)]
use crate::h::impl_measure_backend_new::tests::deviation_error::deviation_error;
use std::convert::Into;

#[test]
fn measure_errors_map_to_probe_errors() {
    assert_eq!(
        deviation_error(MeasureError::Capability("no gpu".into())),
        ProbeError::Unavailable
    );
    assert_eq!(
        deviation_error(MeasureError::Config("bad".into())), ProbeError::Fatal("bad"
        .into())
    );
    assert!(matches!(deviation_error(MeasureError::NoSamples), ProbeError::Failed(_)));
    assert!(
        matches!(deviation_error(MeasureError::Compute("x".into())),
        ProbeError::Failed(_))
    );
}
