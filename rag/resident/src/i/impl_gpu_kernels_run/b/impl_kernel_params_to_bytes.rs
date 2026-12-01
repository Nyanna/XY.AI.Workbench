use crate::a::kernel_params::KernelParams;
use crate::i::impl_gpu_kernels_run::a::params_size::PARAMS_SIZE;
use std::iter::Iterator;
use std::ops::IndexMut;

impl KernelParams {
    pub(crate) fn to_bytes(&self) -> [u8; PARAMS_SIZE] {
        let mut out = [0u8; PARAMS_SIZE];
        let wide = [
            self.slots_addr,
            self.segments_addr,
            self.query_addr,
            self.out_addr,
            self.completed_addr,
            self.block_ctr_addr,
        ];
        for (i, v) in wide.iter().enumerate() {
            out[i * 8..i * 8 + 8].copy_from_slice(&v.to_ne_bytes());
        }
        let narrow = [
            self.ring_cap,
            self.head,
            self.tail,
            self.segment_count,
            self.query_len,
            self._reserved,
        ];
        for (i, v) in narrow.iter().enumerate() {
            let at = 48 + i * 4;
            out[at..at + 4].copy_from_slice(&v.to_ne_bytes());
        }
        out
    }
}
