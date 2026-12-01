use crate::b::doc_source::DocSource;
use crate::b::ram_source::RamSource;
use crate::a::segment_id::SegmentId;
use crate::a::slot_kernel::SlotKernel;
#[cfg(test)]
use crate::g::impl_cpu_measurer_new::a::impl_workload_build::a::impl_ram_source_new::tests::sample_source::sample_source;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn ram_source_offsets_are_prefix_sums_of_bytes() {
    let s = sample_source();
    let seg = SegmentId(1);
    assert_eq!(s.slot_offset(seg, SlotKernel(0)), Some(0));
    assert_eq!(s.slot_offset(seg, SlotKernel(1)), Some(16));
    assert_eq!(s.slot_offset(seg, SlotKernel(2)), Some(16));
    assert_eq!(s.slot_offset(seg, SlotKernel(3)), Some(16));
    assert_eq!(s.slot_offset(seg, SlotKernel(4)), None);
    assert_eq!(s.slot_offset(seg, SlotKernel(u32::MAX)), None);
}
