use crate::g::impl_load_manager_plan::a::access::Access;
use crate::c::entry_set::EntrySet;
use crate::e::load_manager::LoadManager;
use crate::d::load_plan::LoadPlan;
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::mock_index_load::MockIndexLoad;
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::mode::Mode;
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::manager_with::manager_with;
use crate::g::impl_load_manager_plan::a::access::Access::Regular;
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::mode::Mode::Ok;

#[test]
fn manager_survives_concurrent_mixed_use() {
    let (_, m) = manager_with(Ok);
    std::thread::scope(|scope| {
        for t in 0..4u64 {
            let m = &m;
            scope
                .spawn(move || {
                    for i in 0..200u64 {
                        m.mark_segment_loaded(i % 16, 10);
                        m.touch_segment((i + t) % 16);
                        let _ = m
                            .plan(&EntrySet::from_ranges([0..50u64]), Regular);
                        if i % 25 == 0 {
                            m.evict(30);
                        }
                    }
                });
        }
    });
    assert!(m.resident_bytes() <= 160);
}
