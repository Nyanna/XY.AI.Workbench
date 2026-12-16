pub(crate) const DENSE_DOT_BODY: &str = concat!(
    device_common!(),
    r#"
extern "C" __global__ void xy_dense_dot(const KernelParams p) {
  __shared__ float sums[4];
  const unsigned int total = p.tail - p.head;
  const unsigned int b = blockIdx.x;
  if (b < total) {
    const unsigned int slot = ((const unsigned int*)p.slots_addr)[(p.head + b) % p.ring_cap];
    const SegmentEntry* seg = find_segment(p, slot);
    const float* queries = (const float*)p.query_addr;
    float* out = (float*)p.out_addr;
    const T* doc = 0;
    if (seg != 0) {
      doc = (const T*)(seg->base + (unsigned long long)(slot - seg->first_slot) * seg->stride_bytes);
    }
    const int lane = threadIdx.x & 31;
    const int warp = threadIdx.x >> 5;
    for (unsigned int q = 0; q < p.query_len; ++q) {
      float acc = 0.0f;
      if (doc != 0) {
        for (int i = threadIdx.x; i < DIM; i += BLOCK_THREADS) {
          acc += queries[(size_t)q * DIM + i] * load_f(doc, (size_t)i);
        }
      }
      acc = warp_reduce_sum(acc);
      if (lane == 0) sums[warp] = acc;
      __syncthreads();
      if (threadIdx.x == 0) {
        out[(size_t)q * total + b] = (sums[0] + sums[1]) + (sums[2] + sums[3]);
      }
      __syncthreads();
    }
  }
  finish_batch(p);
}
"#
);
