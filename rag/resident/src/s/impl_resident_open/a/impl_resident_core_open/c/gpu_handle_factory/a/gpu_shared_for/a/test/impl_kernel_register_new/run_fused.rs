use crate::a::d_type::DTypeD;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::dev_buf::DevBuf;
use crate::d::event::Event;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fused_spec::FusedSpec;
use crate::d::gpu_kernel_error::GpuKernelError;
use crate::a::kernel_params::KernelParams;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::lcg_gpu::LcgGpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::poison::POISON;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::rig_gpu::RigGpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::sentinel::SENTINEL;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::seg::Seg;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::table::Table;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::wait::Wait;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::assert_close_gpu::assert_closeGpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::build_ring::build_ring;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::build_table::build_table;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fused_reference::fused_reference;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::quantize::quantize;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::random_doc::random_doc;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::settle_gpu::settleGpu;
use std::cmp::Ord;
use std::iter::Iterator;
use std::ops::Index;
use std::ops::IndexMut;
use std::option::Option::None;
use std::option::Option::Some;
use std::vec::Vec;

pub(crate) fn run_fused<const DIM: usize>(
        rig: &mut RigGpu<DIM>,
        rng: &mut LcgGpu,
        spec: FusedSpec,
        wait: Wait,
    ) {
        let dtype = rig.dtype;
        let slot_count = spec.segs.iter().map(|s| s.first + s.count).max().unwrap();
        let mut docs = vec![Vec::new(); slot_count as usize];
        let mut effective = vec![0usize; slot_count as usize];
        for s in &spec.segs {
            for k in 0..s.count {
                let len = match &s.lens {
                    Some(l) => l[k as usize].min(s.pad_len),
                    None => s.pad_len,
                } as usize;
                let mut rows = random_doc(rng, dtype, len * DIM);
                rows.resize(s.pad_len as usize * DIM, quantize(dtype, POISON));
                docs[(s.first + k) as usize] = rows;
                effective[(s.first + k) as usize] = len;
            }
        }
        let table = build_table(&rig.ctx, dtype, &docs, &spec.segs);
        let ring = build_ring(&rig.ctx, spec.ring_cap, spec.head, &spec.order);
        let q = spec.query_len as usize;
        let queries: Vec<f32> = (0..q * DIM).map(|_| rng.next()).collect();
        let query_buf = DevBuf::from_slice(&rig.ctx, &queries);
        let total = spec.order.len();
        let out = DevBuf::from_slice(&rig.ctx, &vec![SENTINEL; total + 1]);
        let p = rig
            .params(
                &ring,
                Some(&table),
                &query_buf,
                &out,
                (spec.ring_cap, spec.head, total as u32, spec.query_len),
            );
        let ev = rig.launch(true, &p).unwrap();
        settleGpu(rig, &p, ev, wait);
        let got = out.read::<f32>(total + 1);
        assert_eq!(got[total], SENTINEL, "write past the output");
        let want = fused_reference(&queries, &docs, &effective, &spec.order, q, DIM);
        assert_closeGpu(&got[..total], &want, "fused_maxsim");
    }
