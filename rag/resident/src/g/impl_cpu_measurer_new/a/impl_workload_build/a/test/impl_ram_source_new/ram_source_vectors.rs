use crate::b::doc_source::DocSource;
use crate::b::ram_source::RamSource;
use crate::a::segment_id::SegmentId;
use crate::a::slot_kernel::SlotKernel;
#[cfg(test)]
use crate::g::impl_cpu_measurer_new::a::impl_workload_build::a::impl_ram_source_new::tests::sample_source::sample_source;
use std::ops::Index;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn ram_source_vectors() {
    let s = sample_source();
    let seg = SegmentId(1);
    assert_eq!(s.slot_vectors(seg, SlotKernel(0)), Some(&[1.0, 2.0, 3.0, 4.0][..]));
    assert_eq!(s.slot_vectors(seg, SlotKernel(1)), None);
    assert_eq!(s.slot_vectors(seg, SlotKernel(2)), Some(&[][..]));
    assert_eq!(s.slot_vectors(seg, SlotKernel(3)), Some(&[5.0, 6.0][..]));
    assert_eq!(s.slot_vectors(seg, SlotKernel(4)), None);
}
