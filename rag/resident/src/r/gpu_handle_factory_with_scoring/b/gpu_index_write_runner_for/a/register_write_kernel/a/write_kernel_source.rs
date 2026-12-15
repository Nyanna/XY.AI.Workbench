use crate::a::arch_level::ArchLevel;
use crate::a::d_type_d::DTypeD;
use crate::b::kernel_source::KernelSource;
use crate::a::write_kernel_name::WRITE_KERNEL_NAME;
use std::option::Option::None;

pub(crate) fn write_kernel_source() -> KernelSource {
    KernelSource {
        name: WRITE_KERNEL_NAME,
        body: WRITE_KERNEL_BODY,
        entry: WRITE_KERNEL_ENTRY,
        dtypes: WRITE_KERNEL_DTYPES,
        precompiled: None,
    }
}

pub(crate) const WRITE_KERNEL_BODY: &str = r#"
__device__ __forceinline__ unsigned int eo_f16_bits(float f) {
    unsigned int x = __float_as_uint(f);
    unsigned int sign = (x >> 16) & 0x8000u;
    unsigned int mag = x & 0x7FFFFFFFu;
    if (mag > 0x7F800000u) return sign | 0x7E00u;
    if (mag >= 0x477FF000u) return sign | 0x7C00u;
    if (mag >= 0x38800000u) {
        unsigned int r = mag - 0x38000000u;
        r = (r + 0xFFFu + ((r >> 13) & 1u)) >> 13;
        return sign | r;
    }
    unsigned int e = mag >> 23;
    if (e < 102u) return sign;
    unsigned int m = (mag & 0x7FFFFFu) | 0x800000u;
    unsigned int s = 126u - e;
    unsigned int q = m >> s;
    unsigned int rem = m & ((1u << s) - 1u);
    unsigned int half = 1u << (s - 1u);
    if (rem > half || (rem == half && (q & 1u))) q++;
    return sign | q;
}

__device__ __forceinline__ unsigned int eo_bf16_bits(float f) {
    unsigned int x = __float_as_uint(f);
    if ((x & 0x7FFFFFFFu) > 0x7F800000u) return ((x >> 16) & 0x8000u) | 0x7FC0u;
    return (x + 0x7FFFu + ((x >> 16) & 1u)) >> 16;
}

struct EmbeddingWriteParams {
    const T* src;
    unsigned char* dst;
    unsigned long long n;
    unsigned int normalize;
    unsigned int out_dtype;
};

extern "C" __global__ void embedding_write(EmbeddingWriteParams p) {
    const T* src = p.src;
    unsigned char* dst = p.dst;
    unsigned int normalize = p.normalize;
    unsigned int out_dtype = p.out_dtype;
    unsigned long long vec = blockIdx.x;
    if (vec >= p.n || out_dtype > 2u) return;
    unsigned int lane = threadIdx.x & 31u;
    const T* row = src + vec * DIM;
    float scale = 1.0f;
    if (normalize != 0u) {
        float acc = 0.0f;
        for (int i = (int)lane; i < DIM; i += 32) {
            float x = load_f(row, (size_t)i);
            acc += x * x;
        }
        acc = warp_reduce_sum(acc);
        float nrm = sqrtf(acc);
        scale = isnan(nrm) ? 1.0f : fmaxf(nrm, 1e-12f);
    }
    unsigned int width = out_dtype == 0u ? 4u : 2u;
    unsigned char* out = dst + vec * DIM * width;
    for (int i = (int)lane; i < DIM; i += 32) {
        float x = load_f(row, (size_t)i);
        if (normalize != 0u) x = x / scale;
        unsigned int bits = out_dtype == 0u ? __float_as_uint(x)
                          : (out_dtype == 1u ? eo_f16_bits(x) : eo_bf16_bits(x));
        unsigned char* p = out + (size_t)i * width;
        p[0] = (unsigned char)(bits & 0xFFu);
        p[1] = (unsigned char)((bits >> 8) & 0xFFu);
        if (width == 4u) {
            p[2] = (unsigned char)((bits >> 16) & 0xFFu);
            p[3] = (unsigned char)((bits >> 24) & 0xFFu);
        }
    }
}
"#;

pub(crate) const WRITE_KERNEL_DTYPES: &[DTypeD] = &[DTypeD::F32];

pub(crate) const WRITE_KERNEL_ENTRY: &str = "embedding_write";

#[cfg(test)]
#[path = "test/write_kernel_source.rs"]
mod tests;
