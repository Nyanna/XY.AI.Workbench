use crate::a::batch_error_bench::BatchErrorBench;
use crate::c::capability_set::CapabilitySet;
use crate::a::name::Name;
use crate::c::batch_size_capability::batch_sizeCapability;
use crate::e::query_count::query_count;
use std::default::Default;
use std::result::Result::Err;
use std::result::Result::Ok;

#[test]
fn query_count_from_combo() {
    let empty = CapabilitySet::default();
    assert_eq!(query_count(&empty, 32), Ok(8));
    let one = CapabilitySet::default().with(crate::c::batch_size_capability::batch_sizeCapability(), "4");
    assert_eq!(query_count(&one, 32), Ok(4));
    let two = CapabilitySet::default()
        .with(crate::c::batch_size_capability::batch_sizeCapability(), "4")
        .with(crate::c::batch_size_capability::batch_sizeCapability(), "8");
    assert_eq!(query_count(&two, 32), Err(BatchErrorBench::Ambiguous { count: 2 }));
}
