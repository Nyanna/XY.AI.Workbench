use crate::i::impl_gpu_kernels_run::a::block_threads::BLOCK_THREADS;
use crate::a::mask_value::MASK_VALUE;
use crate::b::no_valid_token_score::NO_VALID_TOKEN_SCORE;

#[test]
fn constants() {
    assert_eq!(BLOCK_THREADS, 128);
    assert_eq!(NO_VALID_TOKEN_SCORE, - 10_000.0);
    assert_eq!(NO_VALID_TOKEN_SCORE, MASK_VALUE);
}
