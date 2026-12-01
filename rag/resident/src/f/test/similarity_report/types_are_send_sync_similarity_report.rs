use crate::b::knee::Knee;
use crate::c::metrics::Metrics;
use crate::a::report_error::ReportError;
use crate::b::report_hit::ReportHit;
use crate::a::report_options::ReportOptions;
use crate::f::similarity_report::SimilarityReport;
use crate::a::softmax::Softmax;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn types_are_send_syncSimilarityReport() {
    fn assert_send_sync<T: Send + Sync + 'static>() {}
    assert_send_sync::<ReportOptions>();
    assert_send_sync::<ReportHit>();
    assert_send_sync::<Softmax>();
    assert_send_sync::<Knee>();
    assert_send_sync::<Metrics>();
    assert_send_sync::<SimilarityReport>();
    assert_send_sync::<ReportError>();
}
