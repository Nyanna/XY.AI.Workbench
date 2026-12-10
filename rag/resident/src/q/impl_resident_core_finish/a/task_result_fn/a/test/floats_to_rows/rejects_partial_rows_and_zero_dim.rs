use crate::b::resident_task_error::ResidentTaskError;
use crate::q::impl_resident_core_finish::a::task_result_fn::a::floats_to_rows::floats_to_rows;
use std::result::Result::Err;

#[test]
fn rejects_partial_rows_and_zero_dim() {
    assert!(matches!(floats_to_rows(&[1.0, 2.0, 3.0], 2), Err(ResidentTaskError::Contract(_))));
    assert!(matches!(floats_to_rows(&[1.0], 0), Err(ResidentTaskError::Contract(_))));
}
