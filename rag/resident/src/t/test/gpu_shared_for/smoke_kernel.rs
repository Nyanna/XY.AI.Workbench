use crate::a::d_type::DType;
use crate::b::kernel_source::KernelSource;
use std::option::Option::None;

pub(crate) const SMOKE_COUNT: u32 = 1000;

pub(crate) fn smoke_kernel() -> KernelSource {
    KernelSource {
        name: "smoke_write_values",
        body: r#"
struct SmokeParams { unsigned long long out; unsigned int value; unsigned int count; };
extern "C" __global__ void smoke_write_values(SmokeParams p) {
    unsigned int i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i < p.count) ((unsigned int*)p.out)[i] = p.value + i;
}
"#,
        entry: "smoke_write_values",
        dtypes: &[DType::F32],
        precompiled: None,
    }
}
