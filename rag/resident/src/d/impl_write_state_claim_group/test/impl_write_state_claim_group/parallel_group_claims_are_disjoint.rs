#[cfg(test)]
use crate::d::impl_write_state_claim_group::impl_write_state_claim_group::tests::run_threads::run_threads;

#[test]
fn parallel_group_claims_are_disjoint() {
    run_threads(1 << 20, 8, 2000, true);
    run_threads(5_000, 8, 2000, true);
}
