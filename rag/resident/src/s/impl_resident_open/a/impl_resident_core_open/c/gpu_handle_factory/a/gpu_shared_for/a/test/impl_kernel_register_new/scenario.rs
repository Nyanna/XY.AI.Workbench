use crate::a::d_type::DTypeD;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::dense_spec::DenseSpec;
use crate::b::doorbell::Doorbell;
use crate::c::doorbell_error::DoorbellError;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fused_spec::FusedSpec;
use crate::c::gap::Gap;
use crate::h::gpu_kernels::GpuKernels;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::lcg_gpu::LcgGpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::rig_gpu::RigGpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::seg::Seg;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::wait::Wait;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::run_dense::run_dense;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::run_empty::run_empty;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::run_fused::run_fused;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use std::vec::Vec;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::wait::Wait::Event;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::wait::Wait::EventAfterAckProbe;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::wait::Wait::Spin;

pub(crate) fn scenario<const DIM: usize>(dtype: DTypeD) {
        let mut rig = RigGpu::<DIM>::new(dtype);
        let mut rng = LcgGpu(0x1234_5678_9abc_def0);
        run_dense(
            &mut rig,
            &mut rng,
            DenseSpec {
                ranges: &[(0, 4), (4, 3)],
                reverse_table: true,
                ring_cap: 16,
                head: u32::MAX - 2,
                order: &[5, 0, 6, 2, 4, 1, 3],
                query_len: 3,
            },
            EventAfterAckProbe,
        );
        run_fused(
            &mut rig,
            &mut rng,
            FusedSpec {
                segs: vec![
                    Seg { first : 0, count : 4, pad_len : 5, lens : Some(vec![5, 3, 0,
                    1]), }, Seg { first : 4, count : 3, pad_len : 3, lens : None, },
                ],
                ring_cap: 8,
                head: 6,
                order: vec![6, 1, 2, 0, 5, 4, 3],
                query_len: 4,
            },
            Event,
        );
        let big: Vec<u32> = (0..300u32).map(|i| i * 7 % 300).collect();
        run_dense(
            &mut rig,
            &mut rng,
            DenseSpec {
                ranges: &[(0, 300)],
                reverse_table: false,
                ring_cap: 512,
                head: 400,
                order: &big,
                query_len: 2,
            },
            Spin,
        );
        run_fused(
            &mut rig,
            &mut rng,
            FusedSpec {
                segs: vec![
                    Seg { first : 0, count : 257, pad_len : 4, lens : Some((0..257u32)
                    .map(| i | i % 7).collect()), }
                ],
                ring_cap: 300,
                head: 0,
                order: (0..257u32).rev().collect(),
                query_len: 3,
            },
            Spin,
        );
        run_empty(&mut rig, false);
        run_empty(&mut rig, true);
        assert_eq!(rig.kernels.launched(), 6);
        assert_eq!(rig.doorbell.acked(), 6);
        assert!(rig.doorbell.poll().unwrap().is_none());
    }
