use crate::b::region_handle::RegionHandle;
use crate::c::segment_table::SegmentTable;
use crate::c::table_swap_error::TableSwapError;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::seg_table::segTable;
use std::clone::Clone;
use std::ops::Index;
use std::ops::IndexMut;
use std::result::Result::Err;

#[test]
fn decode_rejects_malformed_input() {
    let mut table = SegmentTable::new(2);
    table.add(segTable(0));
    table.add(segTable(64));
    let good = table.encode();
    assert!(
        matches!(SegmentTable::decode(& good[..15]), Err(TableSwapError::Decode(_)))
    );
    assert!(
        matches!(SegmentTable::decode(& good[..good.len() - 1]),
        Err(TableSwapError::Decode(_)))
    );
    let mut longer = good.clone();
    longer.push(0);
    assert!(matches!(SegmentTable::decode(& longer), Err(TableSwapError::Decode(_))));
    let mut reserved = good.clone();
    reserved[12] = 1;
    assert!(matches!(SegmentTable::decode(& reserved), Err(TableSwapError::Decode(_))));
    let mut unknown_arena = good.clone();
    unknown_arena[16..20].copy_from_slice(&999u32.to_le_bytes());
    assert!(
        matches!(SegmentTable::decode(& unknown_arena), Err(TableSwapError::Decode(_)))
    );
    let mut huge_count = good;
    huge_count[8..12].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(
        matches!(SegmentTable::decode(& huge_count), Err(TableSwapError::Decode(_)))
    );
}
