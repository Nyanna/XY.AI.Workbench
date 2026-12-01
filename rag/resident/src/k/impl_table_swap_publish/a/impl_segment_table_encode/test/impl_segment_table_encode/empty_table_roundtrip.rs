use crate::c::segment_table::SegmentTable;
use crate::c::table_swap_error::TableSwapError;

#[test]
fn empty_table_roundtrip() {
    let table = SegmentTable::new(3);
    assert!(table.is_empty());
    let bytes = table.encode();
    assert_eq!(bytes.len(), 16);
    assert_eq!(SegmentTable::decode(& bytes).unwrap(), table);
}
