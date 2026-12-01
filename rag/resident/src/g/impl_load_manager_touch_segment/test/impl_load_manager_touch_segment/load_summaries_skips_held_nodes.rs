use crate::b::index_error::IndexError;
use crate::e::load_manager::LoadManager;
#[cfg(test)]
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::mock_index_load::MockIndexLoad;
#[cfg(test)]
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::mode::Mode;
use crate::a::node_id::NodeId;
use crate::g::impl_load_manager_tier::a::resident_load_strategy::ResidentLoadStrategy;
use crate::a::shared_bytes::SharedBytes;
use crate::b::summary_index::SummaryIndex;
use crate::g::impl_load_manager_tier::a::tier_load_strategy::TierLoadStrategy;
#[cfg(test)]
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::manager_with::manager_with;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::sync::atomic::Ordering;

#[test]
fn load_summaries_skips_held_nodes() {
    let (index, m) = manager_with(Mode::Ok);
    assert_eq!(m.load_summaries(& [NodeId(1), NodeId(2), NodeId(1)]), Ok(2));
    assert_eq!(index.calls.load(Ordering::SeqCst), 2);
    assert_eq!(m.load_summaries(& [NodeId(1), NodeId(2), NodeId(3)]), Ok(1));
    assert_eq!(index.calls.load(Ordering::SeqCst), 3);
    assert_eq!(m.tier(ResidentLoadStrategy::Summary(NodeId(3))), TierLoadStrategy::Summary);
    assert_eq!(m.summary(NodeId(2)).map(| s | s.centroid.len()), Some(2));
    assert_eq!(m.resident_bytes(), (1 + 24) + (2 + 24) + (3 + 24));
}
