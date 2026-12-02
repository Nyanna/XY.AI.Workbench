use crate::t::floats_to_rows::floats_to_rows;
use crate::t::resident_task_error::ResidentTaskError;

#[test]
fn rejects_partial_rows_and_zero_dim() {
    assert!(matches!(floats_to_rows(&[1.0, 2.0, 3.0], 2), Err(ResidentTaskError::Contract(_))));
    assert!(matches!(floats_to_rows(&[1.0], 0), Err(ResidentTaskError::Contract(_))));
}
