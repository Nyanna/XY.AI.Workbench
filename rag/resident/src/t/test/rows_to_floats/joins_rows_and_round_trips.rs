use crate::t::floats_to_rows::floats_to_rows;
use crate::t::rows_to_floats::rows_to_floats;

#[test]
fn joins_rows_and_round_trips() {
    let rows = vec![vec![1.0, 2.0], vec![3.0, 4.0], vec![5.0, 6.0]];
    let (floats, dim) = rows_to_floats(&rows).unwrap();
    assert_eq!(floats, [1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
    assert_eq!(dim, 2);
    assert_eq!(floats_to_rows(&floats, dim).unwrap(), rows);
    assert_eq!(rows_to_floats(&[]).unwrap(), (Vec::new(), 0));
}
