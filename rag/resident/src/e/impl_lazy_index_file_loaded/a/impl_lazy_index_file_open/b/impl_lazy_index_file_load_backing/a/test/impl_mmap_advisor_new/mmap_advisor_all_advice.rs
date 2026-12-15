use crate::a::advice::AdviceAdvice;
use crate::a::advice_error::AdviceError;
use crate::b::advice_target::AdviceTarget;
use crate::a::mmap_advisor::MmapAdvisor;
use crate::a::page_range::PageRange;
use crate::c::advise::advise::advise;
use crate::e::impl_lazy_index_file_loaded::a::impl_lazy_index_file_open::b::impl_lazy_index_file_load_backing::a::impl_mmap_advisor_new::tests::anon_map::anon_map;
use crate::e::impl_lazy_index_file_loaded::a::impl_lazy_index_file_open::b::impl_lazy_index_file_load_backing::a::impl_mmap_advisor_new::tests::r_::r;
use std::clone::Clone;
use std::result::Result::Err;
use crate::a::advice::AdviceAdvice::Cold;
use crate::a::advice::AdviceAdvice::Random;
use crate::a::advice::AdviceAdvice::Sequential;
use crate::a::advice::AdviceAdvice::WillNeed;

#[test]
fn mmap_advisor_all_advice() {
    let map = anon_map(1 << 16);
    let a = MmapAdvisor::new(map.clone());
    assert_eq!(a.len(), 1 << 16);
    for adv in [WillNeed, Sequential, Random, Cold] {
        advise(&a, adv, r(5, 9000)).unwrap();
        advise(&a, adv, r(1 << 15, 1 << 16)).unwrap();
    }
    assert_eq!(map[5], 7);
    assert!(
        matches!(advise(& a, AdviceAdvice::Cold, r(0, (1 << 16) + 1)),
        Err(AdviceError::EndBeyondLen { .. }))
    );
}
