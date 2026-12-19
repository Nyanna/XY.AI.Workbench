use crate::a::data_shape::DataShape;
use crate::a::entry_id::EntryId;
use crate::d::ram_data::RamData;
use crate::c::scored_hit_result::ScoredHitResult;
impl RamData {
    pub(crate) fn shape(&self) -> DataShape {
        match self {
            RamData::TextList(_) => DataShape::TextList,
            RamData::FileIndex(_) => DataShape::FileIndex,
            RamData::TokenSequences(_) => DataShape::TokenSequences,
            RamData::Floats(_) => DataShape::Floats,
            RamData::HitList(_) => DataShape::HitList,
            RamData::ScoredHitResult(_) => DataShape::ScoredHitResult,
        }
    }
}
#[cfg(test)]
#[path = "test/impl_ram_data_shape.rs"]
mod tests;
