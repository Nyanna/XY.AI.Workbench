macro_rules! device_common {
    () => {
        r#"
#define BLOCK_THREADS 128
#define NO_VALID_TOKEN_SCORE (-10000.0f)

struct SegmentEntry {
  unsigned long long base;
  unsigned long long lens_addr;
  unsigned long long stride_bytes;
  unsigned int first_slot;
  unsigned int slot_count;
  unsigned int pad_len;
  unsigned int reserved;
};

struct KernelParams {
  unsigned long long slots_addr;
  unsigned long long segments_addr;
  unsigned long long query_addr;
  unsigned long long out_addr;
  unsigned long long completed_addr;
  unsigned long long block_ctr_addr;
  unsigned int ring_cap;
  unsigned int head;
  unsigned int tail;
  unsigned int segment_count;
  unsigned int query_len;
  unsigned int reserved;
};

static_assert(sizeof(SegmentEntry) == 40, "SegmentEntry layout");
static_assert(sizeof(KernelParams) == 72, "KernelParams layout");

__device__ __forceinline__ const SegmentEntry* find_segment(const KernelParams& p, unsigned int slot) {
  const SegmentEntry* s = (const SegmentEntry*)p.segments_addr;
  for (unsigned int i = 0; i < p.segment_count; ++i) {
    if (slot - s[i].first_slot < s[i].slot_count) return s + i;
  }
  return 0;
}

__device__ __forceinline__ void finish_batch(const KernelParams& p) {
  __shared__ unsigned int is_last;
  __threadfence();
  __syncthreads();
  if (threadIdx.x == 0) {
    unsigned int done = atomicAdd((unsigned int*)p.block_ctr_addr, 1u) + 1u;
    is_last = (done == gridDim.x) ? 1u : 0u;
  }
  __syncthreads();
  if (is_last != 0u && threadIdx.x == 0) {
    __threadfence();
    *(volatile unsigned int*)p.block_ctr_addr = 0u;
    unsigned long long previous;
    asm volatile("atom.add.release.sys.u64 %0, [%1], %2;"
                 : "=l"(previous)
                 : "l"(p.completed_addr), "l"(1ull)
                 : "memory");
  }
}
"#
    };
}
