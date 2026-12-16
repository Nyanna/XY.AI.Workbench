pub(crate) const WRITE_VALUES: &str = r#"
struct Params { unsigned long long out; unsigned int value; unsigned int count; unsigned long long spin; };
extern "C" __global__ void write_values(Params p) {
    if (blockIdx.x == 0 && threadIdx.x == 0 && p.spin > 0) {
        long long start = clock64();
        while (clock64() - start < (long long)p.spin) {}
    }
    unsigned int i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i < p.count) ((unsigned int*)p.out)[i] = p.value + i;
}
"#;
