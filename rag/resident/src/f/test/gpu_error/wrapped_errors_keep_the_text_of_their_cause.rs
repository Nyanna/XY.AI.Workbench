use crate::a::budget_error::BudgetError::DoesNotFit;
use crate::f::gpu_error::GpuError::Budget;
use crate::f::gpu_error::GpuError::LaneSet;
use crate::f::gpu_error::GpuError::Lifecycle;
use crate::f::gpu_error::GpuError::Subengine;
use crate::a::lane_set_error::LaneSetError::NoLanes;
use crate::b::lifecycle_error::LifecycleError::Failed;
use crate::b::subengine_error::SubengineError::NotActive;
use std::string::ToString;

#[test]
fn wrapped_errors_keep_the_text_of_their_cause() {
    let e = LaneSet(NoLanes);
    assert!(e.to_string().contains(& NoLanes.to_string()));
    let e = Budget(DoesNotFit {
        requested: 2,
        usable: 1,
    });
    assert!(
        e.to_string().contains(& format!("{}", DoesNotFit { requested : 2,
        usable : 1 }))
    );
    let e = Subengine(NotActive);
    assert_eq!(e.to_string(), NotActive.to_string());
    let e = Lifecycle(Failed("nope".to_string()));
    assert!(e.to_string().contains("nope"));
}
