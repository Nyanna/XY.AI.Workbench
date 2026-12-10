use crate::b::resident_task_error::ResidentTaskError;
use crate::q::impl_resident_core_finish::a::task_result_fn::a::floats_to_rows::floats_to_rows;

#[test]
fn splits_row_major_floats() {
    let rows = floats_to_rows(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0], 3).unwrap();
    assert_eq!(rows, [vec![1.0, 2.0, 3.0], vec![4.0, 5.0, 6.0]]);
    assert!(floats_to_rows(&[], 3).unwrap().is_empty());
}
