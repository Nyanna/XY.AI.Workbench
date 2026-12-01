use crate::g::impl_load_manager_plan::a::access::Access;
use crate::c::entry_set::EntrySet;
use crate::e::load_manager::LoadManager;
use crate::d::load_plan::LoadPlan;
#[cfg(test)]
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::mock_index_load::MockIndexLoad;
#[cfg(test)]
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::mode::Mode;
#[cfg(test)]
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::manager_with::manager_with;

#[test]
fn manager_survives_concurrent_mixed_use() {
    let (_, m) = manager_with(Mode::Ok);
    std::thread::scope(|scope| {
        for t in 0..4u64 {
            let m = &m;
            scope
                .spawn(move || {
                    for i in 0..200u64 {
                        m.mark_segment_loaded(i % 16, 10);
                        m.touch_segment((i + t) % 16);
                        let _ = m
                            .plan(&EntrySet::from_ranges([0..50u64]), Access::Regular);
                        if i % 25 == 0 {
                            m.evict(30);
                        }
                    }
                });
        }
    });
    assert!(m.resident_bytes() <= 160);
}
