#[cfg(test)]
use crate::d::impl_write_state_claim_group::impl_write_state_claim_group::tests::run_threads::run_threads;

#[test]
fn parallel_single_claims_are_disjoint() {
    run_threads(1 << 20, 8, 2000, false);
    run_threads(5_000, 8, 2000, false);
}
