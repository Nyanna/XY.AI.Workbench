use crate::a::mask_value::MASK_VALUE;
use crate::a::dot_cpu::dotCpu;

pub(crate) fn max_sim_checked(query: &[f32], doc: &[f32], dim: usize) -> f32 {
    let q_tokens = query.len() / dim;
    if q_tokens == 0 {
        return 0.0;
    }
    if doc.is_empty() {
        return MASK_VALUE * q_tokens as f32;
    }
    let mut total = 0.0f32;
    for q in query.chunks_exact(dim) {
        let mut m = f32::NEG_INFINITY;
        for d in doc.chunks_exact(dim) {
            let s = dotCpu(q, d);
            if s > m {
                m = s;
            }
        }
        total += m;
    }
    total
}
