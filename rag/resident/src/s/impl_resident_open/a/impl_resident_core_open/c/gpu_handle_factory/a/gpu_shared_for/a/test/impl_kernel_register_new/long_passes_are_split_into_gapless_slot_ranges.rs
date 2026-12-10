use crate::c::combination::Combination;
use crate::a::d_type::DType;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fx_gpu::FxGpu;
use crate::i::gpu_measurer::GpuMeasurer;
use crate::f::measure::Measure;
use crate::e::measure_error::MeasureError;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_rig::MockRig;
use crate::a::never_pending::NeverPending;
use crate::a::plan::Plan;
use crate::a::time_probe::TimeProbe;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::combo_gpu::comboGpu;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_with_gpu::fixture_withGpu;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::ops::Index;
use std::ops::Range;
use std::sync::Arc;
use std::vec::Vec;

#[test]
fn long_passes_are_split_into_gapless_slot_ranges() {
    let fx = fixture_withGpu(400_000.0, Arc::new(NeverPending));
    let probe = fx.gpu.time_probe(&comboGpu("2")).unwrap();
    assert_eq!(probe, TimeProbe::Time(20_000_000.0 / 2.0));
    assert_eq!(
        fx.plans(), vec![Plan { reps : 1, slots_per_launch : 12, group_reps : 1 }]
    );
    let calls = fx.rigGpu.calls.lock().unwrap().clone();
    let measured: Vec<Range<u32>> = calls[calls.len() - 5..]
        .iter()
        .map(|c| c.2.clone())
        .collect();
    assert_eq!(measured, vec![0..12, 12..24, 24..36, 36..48, 48..50]);
    assert_eq!(calls[calls.len() - 6].2, 0..50);
    assert!(calls.iter().all(| c | c.0 == DType::F32 && c.1 == 2));
}
