use crate::b::doc_source::DocSource;
use crate::b::ram_source::RamSource;
use crate::a::segment_id::SegmentId;
use crate::a::slot_kernel::SlotKernel;
#[cfg(test)]
use crate::g::impl_cpu_measurer_new::a::impl_workload_build::a::impl_ram_source_new::tests::sample_source::sample_source;
use std::clone::Clone;
use std::iter::Iterator;
use std::option::Option::Some;
use std::vec::Vec;

#[test]
fn ram_source_usable_as_trait_object_across_threads() {
    let s: std::sync::Arc<dyn DocSource> = std::sync::Arc::new(sample_source());
    let handles: Vec<_> = (0..4)
        .map(|_| {
            let s = s.clone();
            std::thread::spawn(move || s.slot_offset(SegmentId(1), SlotKernel(3)))
        })
        .collect();
    for h in handles {
        assert_eq!(h.join().unwrap(), Some(16));
    }
}
