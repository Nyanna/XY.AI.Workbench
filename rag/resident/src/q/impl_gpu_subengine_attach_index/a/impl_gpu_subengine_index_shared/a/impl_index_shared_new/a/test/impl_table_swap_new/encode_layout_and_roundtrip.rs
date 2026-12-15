use crate::a::arena_kind::ArenaKind;
use crate::a::generation::Generation;
use crate::b::region_error::RegionError;
use crate::b::region_handle::RegionHandle;
use crate::c::segment_table::SegmentTable;
use crate::c::table_swap_error::TableSwapError;
use crate::q::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::seg_table::segTable;
use std::convert::From;
use std::ops::Index;
use crate::a::arena_kind::ArenaKind::IndexSegments;
use crate::a::arena_kind::ArenaKind::Weights;

#[test]
fn encode_layout_and_roundtrip() {
    let mut table = SegmentTable::new(7);
    table
        .add(
            RegionHandle::new(
                    IndexSegments,
                    0x1122_3344_5566_7788,
                    4096,
                    Generation(9),
                )
                .unwrap(),
        );
    table
        .add(
            RegionHandle::new(Weights, 8, 16, Generation(u64::from(u32::MAX)))
                .unwrap(),
        );
    table.add(segTable(512));
    let bytes = table.encode();
    assert_eq!(bytes.len(), 16 + 24 * 3);
    assert_eq!(bytes.len(), table.encoded_len());
    assert_eq!(& bytes[0..8], & 7u64.to_le_bytes());
    assert_eq!(& bytes[8..12], & 3u32.to_le_bytes());
    assert_eq!(& bytes[12..16], & 0u32.to_le_bytes());
    assert_eq!(& bytes[16..20], & 1u32.to_le_bytes());
    assert_eq!(& bytes[20..24], & 9u32.to_le_bytes());
    assert_eq!(& bytes[24..32], & 0x1122_3344_5566_7788u64.to_le_bytes());
    assert_eq!(& bytes[32..40], & 4096u64.to_le_bytes());
    assert_eq!(& bytes[40..44], & 0u32.to_le_bytes());
    assert_eq!(SegmentTable::decode(& bytes).unwrap(), table);
}
