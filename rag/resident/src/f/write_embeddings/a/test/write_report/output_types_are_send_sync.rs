use crate::d::output_error::OutputError;
use crate::f::write_embeddings::a::write_report::WriteReport;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn output_types_are_send_sync() {
    fn check<T: Send + Sync>() {}
    check::<OutputError>();
    check::<WriteReport>();
}
