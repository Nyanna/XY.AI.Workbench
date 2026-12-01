use crate::a::max_reps::MAX_REPS;
use crate::a::plan::Plan;
use std::ops::Fn;

#[test]
fn plan_follows_the_pass_time() {
    let plan = |t| Plan::from_pass(t, 50, 10_000_000, 5_000_000);
    assert_eq!(
        plan(1_000_000.0), Plan { reps : 10, slots_per_launch : 50, group_reps : 5 }
    );
    assert_eq!(
        plan(5_000_000.0), Plan { reps : 2, slots_per_launch : 50, group_reps : 1 }
    );
    assert_eq!(
        plan(20_000_000.0), Plan { reps : 1, slots_per_launch : 12, group_reps : 1 }
    );
    assert_eq!(plan(1e12), Plan { reps : 1, slots_per_launch : 1, group_reps : 1 });
    assert_eq!(plan(0.0).reps, MAX_REPS);
    assert_eq!(plan(1e-9).reps, MAX_REPS);
}
