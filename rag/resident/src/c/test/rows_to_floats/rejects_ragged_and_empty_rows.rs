use crate::b::resident_task_error::ResidentTaskError;
use crate::c::rows_to_floats::rows_to_floats;
use std::result::Result::Err;
use std::vec::Vec;

#[test]
fn rejects_ragged_and_empty_rows() {
    let ragged = rows_to_floats(&[vec![1.0, 2.0], vec![3.0]]).unwrap_err();
    let ResidentTaskError::Contract(text) = ragged else {
        panic!("ragged rows must be a contract error");
    };
    assert!(text.contains("row 1"), "{text}");
    assert!(matches!(rows_to_floats(&[Vec::new()]), Err(ResidentTaskError::Contract(_))));
}
