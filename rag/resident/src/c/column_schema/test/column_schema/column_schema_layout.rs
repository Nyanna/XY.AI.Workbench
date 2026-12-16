use crate::a::col_change_stamp::COL_CHANGE_STAMP;
use crate::a::col_char_end::COL_CHAR_END;
use crate::a::col_char_start::COL_CHAR_START;
use crate::a::col_checksum::COL_CHECKSUM;
use crate::a::col_entry_id::COL_ENTRY_ID;
use crate::a::col_meta_extension::COL_META_EXTENSION;
use crate::a::col_target_file::COL_TARGET_FILE;
use crate::a::col_vector::COL_VECTOR;
use crate::b::format_error::FormatError;
use crate::c::column_schema::column_schema::column_schema;
use arrow::datatypes::DataType::FixedSizeList;
use arrow::datatypes::DataType;
use std::iter::Iterator;
use std::vec::Vec;

#[test]
fn column_schema_layout() {
    let s = column_schema(384).unwrap();
    let names: Vec<&str> = s.fields().iter().map(|f| f.name().as_str()).collect();
    assert_eq!(
        names, [COL_ENTRY_ID, COL_CHANGE_STAMP, COL_VECTOR, COL_TARGET_FILE,
        COL_CHAR_START, COL_CHAR_END, COL_CHECKSUM, COL_META_EXTENSION]
    );
    assert!(s.fields().iter().all(| f | ! f.is_nullable()));
    assert_eq!(s.field(0).data_type(), & DataType::UInt64);
    assert_eq!(s.field(1).data_type(), & DataType::UInt64);
    match s.field(2).data_type() {
        FixedSizeList(item, n) => {
            assert_eq!(* n, 384);
            assert_eq!(item.name(), "item");
            assert_eq!(item.data_type(), & DataType::Float16);
            assert!(! item.is_nullable());
        }
        other => panic!("unexpected vector type {other:?}"),
    }
    assert_eq!(s.field(3).data_type(), & DataType::Utf8);
    for i in 4..7 {
        assert_eq!(s.field(i).data_type(), & DataType::UInt64);
    }
    assert_eq!(s.field(7).data_type(), & DataType::Binary);
}
