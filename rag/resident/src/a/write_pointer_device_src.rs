/// CUDA C++ source for producer kernels; define it once per translation unit.
pub(crate) const WRITE_POINTER_DEVICE_SRC: &str = r#"
#ifndef XY_WRITE_POINTER_DEVICE_H
#define XY_WRITE_POINTER_DEVICE_H

#define WP_INVALID_OFFSET 0xffffffffffffffffull

struct WriteState {
  unsigned long long ptr;
  unsigned long long overflow_min;
  unsigned long long capacity;
  unsigned int overflow_flag;
  unsigned int logged;
};

static_assert(sizeof(WriteState) == 32, "WriteState layout");

__device__ __forceinline__ unsigned long long wp_sat_add(unsigned long long a, unsigned long long b) {
  const unsigned long long s = a + b;
  return s < a ? 0xffffffffffffffffull : s;
}

__device__ __forceinline__ bool wp_fits(const WriteState* s, unsigned long long pos, unsigned long long len) {
  const unsigned long long end = pos + len;
  return end >= pos && end <= s->capacity;
}

__device__ __forceinline__ void wp_fail(WriteState* s, unsigned long long pos) {
  atomicMin(&s->overflow_min, pos);
  atomicExch(&s->overflow_flag, 1u);
  atomicCAS(&s->logged, 0u, 1u);
}

__device__ __forceinline__ unsigned long long wp_claim(WriteState* s, unsigned long long len) {
  const unsigned long long old = atomicAdd(&s->ptr, len);
  if (wp_fits(s, old, len)) return old;
  wp_fail(s, old);
  return WP_INVALID_OFFSET;
}

__device__ __forceinline__ unsigned long long wp_claim_warp(WriteState* s, unsigned long long len) {
  const unsigned int mask = __activemask();
  unsigned int lane;
  asm volatile("mov.u32 %0, %%laneid;" : "=r"(lane));
  const unsigned int last = 31u - (unsigned int)__clz((int)mask);
  unsigned long long prefix = 0ull;
  unsigned long long total = 0ull;
  if ((mask & (mask + 1u)) == 0u) {
    unsigned long long inclusive = len;
    for (unsigned int d = 1u; d < 32u; d <<= 1) {
      const unsigned long long v = __shfl_up_sync(mask, inclusive, d);
      if (lane >= d) inclusive = wp_sat_add(inclusive, v);
    }
    const unsigned long long before = __shfl_up_sync(mask, inclusive, 1);
    prefix = (lane == 0u) ? 0ull : before;
    total = __shfl_sync(mask, inclusive, last);
  } else {
    unsigned int rest = mask;
    while (rest != 0u) {
      const unsigned int src = (unsigned int)__ffs((int)rest) - 1u;
      const unsigned long long v = __shfl_sync(mask, len, src);
      if (src < lane) prefix = wp_sat_add(prefix, v);
      total = wp_sat_add(total, v);
      rest &= rest - 1u;
    }
  }
  unsigned long long base = 0ull;
  if (lane == last) base = atomicAdd(&s->ptr, total);
  base = __shfl_sync(mask, base, last);
  const unsigned long long pos = base + prefix;
  const bool ok = pos >= base && wp_fits(s, pos, len);
  const unsigned int failed = __ballot_sync(mask, !ok);
  if (failed != 0u && lane == (unsigned int)__ffs((int)failed) - 1u) wp_fail(s, pos);
  return ok ? pos : WP_INVALID_OFFSET;
}

#endif
"#;

#[cfg(test)]
#[path = "test/write_pointer_device_src.rs"]
mod tests;
