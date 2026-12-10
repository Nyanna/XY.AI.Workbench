use crate::a::d_type::DType;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::dense_spec::DenseSpec;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::dev_buf::DevBuf;
use crate::d::event::Event;
use crate::d::gpu_kernel_error::GpuKernelError;
use crate::a::kernel_params::KernelParams;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::lcg_gpu::LcgGpu;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::rig_gpu::RigGpu;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::sentinel::SENTINEL;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::seg::Seg;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::table::Table;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::wait::Wait;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::assert_close_gpu::assert_closeGpu;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::build_ring::build_ring;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::build_table::build_table;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::random_doc::random_doc;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::settle_gpu::settleGpu;
use std::convert::From;
use std::iter::Iterator;
use std::ops::Index;
use std::ops::IndexMut;
use std::option::Option::None;
use std::option::Option::Some;
use std::vec::Vec;

pub(crate) fn run_dense<const DIM: usize>(
        rig: &mut RigGpu<DIM>,
        rng: &mut LcgGpu,
        spec: DenseSpec<'_>,
        wait: Wait,
    ) {
        let dtype = rig.dtype;
        let slot_count: u32 = spec.ranges.iter().map(|r| r.1).sum();
        let docs: Vec<Vec<f32>> = (0..slot_count)
            .map(|_| random_doc(rng, dtype, DIM))
            .collect();
        let mut segs: Vec<Seg> = spec
            .ranges
            .iter()
            .map(|&(first, count)| Seg {
                first,
                count,
                pad_len: 0,
                lens: None,
            })
            .collect();
        if spec.reverse_table {
            segs.reverse();
        }
        let table = build_table(&rig.ctx, dtype, &docs, &segs);
        let ring = build_ring(&rig.ctx, spec.ring_cap, spec.head, spec.order);
        let q = spec.query_len as usize;
        let queries: Vec<f32> = (0..q * DIM).map(|_| rng.next()).collect();
        let query_buf = DevBuf::from_slice(&rig.ctx, &queries);
        let total = spec.order.len();
        let out = DevBuf::from_slice(&rig.ctx, &vec![SENTINEL; q * total + 1]);
        let p = rig
            .params(
                &ring,
                Some(&table),
                &query_buf,
                &out,
                (spec.ring_cap, spec.head, total as u32, spec.query_len),
            );
        assert_eq!(p.slot_total() as usize, total);
        let ev = rig.launch(false, &p).unwrap();
        settleGpu(rig, &p, ev, wait);
        let got = out.read::<f32>(q * total + 1);
        assert_eq!(got[q * total], SENTINEL, "write past the output");
        let mut want = vec![0f64; q * total];
        for (b, slot) in spec.order.iter().enumerate() {
            for qi in 0..q {
                want[qi * total + b] = (0..DIM)
                    .map(|i| {
                        f64::from(queries[qi * DIM + i])
                            * f64::from(docs[*slot as usize][i])
                    })
                    .sum();
            }
        }
        assert_closeGpu(&got[..q * total], &want, "dense_dot");
    }
