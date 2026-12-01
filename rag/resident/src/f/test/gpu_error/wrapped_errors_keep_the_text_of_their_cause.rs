use crate::a::budget_error::BudgetError;
use crate::f::gpu_error::GpuError;
use crate::a::lane_set_error::LaneSetError;
use crate::b::lifecycle_error::LifecycleError;
use crate::b::subengine_error::SubengineError;
use std::string::ToString;

#[test]
fn wrapped_errors_keep_the_text_of_their_cause() {
    let e = GpuError::LaneSet(LaneSetError::NoLanes);
    assert!(e.to_string().contains(& LaneSetError::NoLanes.to_string()));
    let e = GpuError::Budget(BudgetError::DoesNotFit {
        requested: 2,
        usable: 1,
    });
    assert!(
        e.to_string().contains(& format!("{}", BudgetError::DoesNotFit { requested : 2,
        usable : 1 }))
    );
    let e = GpuError::Subengine(SubengineError::NotActive);
    assert_eq!(e.to_string(), SubengineError::NotActive.to_string());
    let e = GpuError::Lifecycle(LifecycleError::Failed("nope".to_string()));
    assert!(e.to_string().contains("nope"));
}
