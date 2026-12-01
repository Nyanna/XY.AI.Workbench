pub(crate) const SCORE_NEGL2_BODY: &str = r#"
extern "C" __global__ void score_negl2_rows(
    const T* rows, const T* query, float* out, unsigned int n_rows) {
    size_t warp = ((size_t)blockIdx.x * blockDim.x + threadIdx.x) >> 5;
    unsigned int lane = threadIdx.x & 31u;
    if (warp >= n_rows) return;
    const T* row = rows + warp * DIM;
    float acc = 0.0f;
    for (int i = (int)lane; i < DIM; i += 32) {
        float d = load_f(query, (size_t)i) - load_f(row, (size_t)i);
        acc += d * d;
    }
    acc = warp_reduce_sum(acc);
    if (lane == 0) out[warp] = -acc;
}
"#;

#[cfg(test)]
#[path = "test/score_negl2_body.rs"]
mod tests;
