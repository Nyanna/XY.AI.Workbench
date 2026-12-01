pub(crate) const FUSED_MAXSIM_BODY: &str = concat!(
    device_common!(),
    r#"
extern "C" __global__ void xy_fused_maxsim(const KernelParams p) {
  __shared__ float maxes[4];
  const unsigned int total = p.tail - p.head;
  const unsigned int b = blockIdx.x;
  if (b < total) {
    const unsigned int slot = ((const unsigned int*)p.slots_addr)[(p.head + b) % p.ring_cap];
    const SegmentEntry* seg = find_segment(p, slot);
    const float* queries = (const float*)p.query_addr;
    const T* doc = 0;
    unsigned int len = 0;
    if (seg != 0) {
      doc = (const T*)(seg->base + (unsigned long long)(slot - seg->first_slot) * seg->stride_bytes);
      len = seg->pad_len;
      if (seg->lens_addr != 0ull) {
        const unsigned int listed = ((const unsigned int*)seg->lens_addr)[slot - seg->first_slot];
        len = listed < len ? listed : len;
      }
    }
    const int lane = threadIdx.x & 31;
    const int warp = threadIdx.x >> 5;
    const float neg_inf = __int_as_float(0xff800000);
    float sum = 0.0f;
    for (unsigned int t = 0; t < p.query_len; ++t) {
      const float* qt = queries + (size_t)t * DIM;
      float best = neg_inf;
      for (unsigned int d = threadIdx.x; d < len; d += BLOCK_THREADS) {
        const T* row = doc + (size_t)d * DIM;
        float acc = 0.0f;
        for (int i = 0; i < DIM; ++i) {
          acc += qt[i] * load_f(row, (size_t)i);
        }
        best = fmaxf(best, acc);
      }
      best = warp_reduce_max(best);
      if (lane == 0) maxes[warp] = best;
      __syncthreads();
      const float m = fmaxf(fmaxf(maxes[0], maxes[1]), fmaxf(maxes[2], maxes[3]));
      sum += (len == 0) ? NO_VALID_TOKEN_SCORE : m;
      __syncthreads();
    }
    if (threadIdx.x == 0) {
      ((float*)p.out_addr)[b] = sum;
    }
  }
  finish_batch(p);
}
"#
);
