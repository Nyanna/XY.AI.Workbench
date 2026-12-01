use crate::i::register_score_kernels::a::entry_score_dot::ENTRY_SCORE_DOT;
use crate::i::register_score_kernels::a::entry_score_negl2::ENTRY_SCORE_NEGL2;
use crate::i::register_score_kernels::a::score_dot_body::SCORE_DOT_BODY;
use crate::i::register_score_kernels::a::score_negl2_body::SCORE_NEGL2_BODY;

#[test]
fn kernel_bodies_use_only_the_prelude() {
    for (body, entry) in [
        (SCORE_DOT_BODY, ENTRY_SCORE_DOT),
        (SCORE_NEGL2_BODY, ENTRY_SCORE_NEGL2),
    ] {
        assert!(body.contains(& format!("extern \"C\" __global__ void {entry}(")));
        assert!(body.contains("DIM"));
        assert!(body.contains("load_f"));
        assert!(body.contains("warp_reduce_sum"));
        for banned in ["TILE", "bf16", "bfloat", "mma", "__CUDA_ARCH__", "printf"] {
            assert!(! body.contains(banned), "{banned} in {entry}");
        }
    }
}
