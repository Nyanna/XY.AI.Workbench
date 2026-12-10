use crate::a::d_type::DType;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::dev_buf::DevBuf;
use crate::b::doorbell::Doorbell;
use crate::d::event::Event;
use crate::d::gpu_kernel_error::GpuKernelError;
use crate::h::gpu_kernels::GpuKernels;
use crate::a::kernel_params::KernelParams;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::lcg_gpu::LcgGpu;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::poison::POISON;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::rig_gpu::RigGpu;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::sentinel::SENTINEL;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::seg::Seg;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::table::Table;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::assert_close_gpu::assert_closeGpu;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::build_ring::build_ring;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::build_table::build_table;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fused_reference::fused_reference;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::quantize::quantize;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::random_doc::random_doc;
use std::convert::From;
use std::iter::Iterator;
use std::mem::drop;
use std::ops::Index;
use std::option::Option::None;
use std::option::Option::Some;
use std::vec::Vec;

/// Repeats many-block batches and reads the output as soon as the doorbell moves; the
    /// output is reset to a sentinel before each launch, so a result that is not yet visible
    /// when `completed` advances shows up as a sentinel value.
    pub(crate) fn stress<const DIM: usize>(dtype: DType, iterations: usize) {
        let mut rig = RigGpu::<DIM>::new(dtype);
        let mut rng = LcgGpu(0xfeed_beef_0123_4567);
        let n = 1024u32;
        let docs: Vec<Vec<f32>> = (0..n)
            .map(|_| random_doc(&mut rng, dtype, DIM))
            .collect();
        let segs = [
            Seg {
                first: 0,
                count: n,
                pad_len: 0,
                lens: None,
            },
        ];
        let table = build_table(&rig.ctx, dtype, &docs, &segs);
        let order: Vec<u32> = (0..n).rev().collect();
        let ring = build_ring(&rig.ctx, n, 5, &order);
        let queries: Vec<f32> = (0..DIM).map(|_| rng.next()).collect();
        let query_buf = DevBuf::from_slice(&rig.ctx, &queries);
        let out = DevBuf::from_slice(&rig.ctx, &vec![SENTINEL; n as usize]);
        let p = rig.params(&ring, Some(&table), &query_buf, &out, (n, 5, n, 1));
        let want: Vec<f64> = order
            .iter()
            .map(|s| {
                (0..DIM)
                    .map(|i| f64::from(queries[i]) * f64::from(docs[*s as usize][i]))
                    .sum()
            })
            .collect();
        for it in 0..iterations {
            out.fill(&vec![SENTINEL; n as usize]);
            drop(rig.launch(false, &p).unwrap());
            rig.wait_by_spinning();
            let got = out.read::<f32>(n as usize);
            assert_closeGpu(&got, &want, &format!("dense iteration {it}"));
        }
        let m = 512u32;
        let pad = 4u32;
        let lens: Vec<u32> = (0..m).map(|i| i % 5).collect();
        let effective: Vec<usize> = lens.iter().map(|l| *l as usize).collect();
        let mut fdocs = Vec::new();
        for l in &lens {
            let mut rows = random_doc(&mut rng, dtype, *l as usize * DIM);
            rows.resize(pad as usize * DIM, quantize(dtype, POISON));
            fdocs.push(rows);
        }
        let fsegs = [
            Seg {
                first: 0,
                count: m,
                pad_len: pad,
                lens: Some(lens),
            },
        ];
        let ftable = build_table(&rig.ctx, dtype, &fdocs, &fsegs);
        let forder: Vec<u32> = (0..m).collect();
        let fring = build_ring(&rig.ctx, m, 0, &forder);
        let q = 3usize;
        let fqueries: Vec<f32> = (0..q * DIM).map(|_| rng.next()).collect();
        let fquery_buf = DevBuf::from_slice(&rig.ctx, &fqueries);
        let fout = DevBuf::from_slice(&rig.ctx, &vec![SENTINEL; m as usize]);
        let fp = rig
            .params(&fring, Some(&ftable), &fquery_buf, &fout, (m, 0, m, q as u32));
        let fwant = fused_reference(&fqueries, &fdocs, &effective, &forder, q, DIM);
        for it in 0..iterations {
            fout.fill(&vec![SENTINEL; m as usize]);
            drop(rig.launch(true, &fp).unwrap());
            rig.wait_by_spinning();
            let got = fout.read::<f32>(m as usize);
            assert_closeGpu(&got, &fwant, &format!("fused iteration {it}"));
        }
        assert_eq!(rig.kernels.launched(), 2 * iterations as u64);
        assert_eq!(rig.doorbell.acked(), 2 * iterations as u64);
    }
