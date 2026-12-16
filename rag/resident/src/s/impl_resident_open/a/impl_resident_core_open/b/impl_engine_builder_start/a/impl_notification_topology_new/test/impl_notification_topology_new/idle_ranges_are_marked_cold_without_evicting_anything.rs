use crate::a::advice_advice::AdviceAdvice;
use crate::b::byte_range::ByteRange;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::counting_advisor::CountingAdvisor;
use crate::c::cpu_error::CpuError;
use crate::j::impl_cpu_manager_attach::a::cpu_index_spec::CpuIndexSpec;
use crate::i::cpu_manager::CpuManager;
use crate::j::cpu_subengine::CpuSubengine;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::dim_cpu::DIMCpu;
use crate::a::entry_id::EntryId;
use crate::b::index_header::IndexHeader;
use crate::a::index_id::IndexId;
use crate::g::index_residency::IndexResidency;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::header_cpu::headerCpu;
use crate::a::lock::lock;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::spec_cpu::specCpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::sub::sub;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::convert::From;
use std::iter::Iterator;
use std::ops::Add;
use std::option::Option::Some;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::Mutex;
use std::time::Duration;
use std::time::Instant;
use std::vec::Vec;

#[test]
fn idle_ranges_are_marked_cold_without_evicting_anything() {
    let advisor = Arc::new(CountingAdvisor(Mutex::new(Vec::new())));
    let sub = sub();
    let mut with_advisor = specCpu(
        "idx",
        PathBuf::from("/nonexistent/idx.parquet"),
        headerCpu(DIMCpu),
    );
    with_advisor.advisor = Some(advisor.clone());
    with_advisor.idle_after = Duration::from_secs(10);
    sub.manager().attach(with_advisor).unwrap();
    sub.manager()
        .attach(specCpu("quiet", PathBuf::from("/nonexistent/q.parquet"), headerCpu(DIMCpu)))
        .unwrap();
    let residency = sub.manager().residency(&IndexId::new("idx")).unwrap();
    residency
        .secure_residency(ByteRange {
            first: EntryId(1),
            count: 2,
            offset: 100,
            len: 50,
        });
    residency
        .secure_residency(ByteRange {
            first: EntryId(3),
            count: 2,
            offset: 200,
            len: 50,
        });
    assert_eq!(lock(& advisor.0).len(), 2);
    assert_eq!(sub.manager().mark_idle_cold(Instant::now()), 0);
    let later = Instant::now() + Duration::from_secs(11);
    assert!(sub.evict_expired(later).is_empty());
    let cold: Vec<_> = lock(&advisor.0)
        .iter()
        .filter(|(_, _, a)| *a == AdviceAdvice::Cold)
        .cloned()
        .collect();
    assert_eq!(cold.len(), 2);
    assert_eq!(sub.manager().mark_idle_cold(later), 0);
}
