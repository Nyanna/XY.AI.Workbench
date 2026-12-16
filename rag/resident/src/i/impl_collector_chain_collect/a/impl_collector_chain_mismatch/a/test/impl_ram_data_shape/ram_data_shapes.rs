use crate::a::data_shape::DataShape;
use crate::a::entry_id::EntryId;
use crate::b::hit_result::HitResult;
use crate::c::scored_hit_result::ScoredHitResult;
use crate::d::ram_data::RamData::HitList;
use crate::d::ram_data::RamData::ScoredHitResult as RamDataScoredHitResult;

#[test]
fn ram_data_shapes() {
    let hits = HitList(vec![(EntryId(1), 0.5)]);
    assert_eq!(hits.shape(), DataShape::HitList);
    let result = RamDataScoredHitResult(ScoredHitResult {
        scored_count: 1,
        dropped_count: 0,
        hits: vec![],
    });
    assert_eq!(result.shape(), DataShape::ScoredHitResult);
}
