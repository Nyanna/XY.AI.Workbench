use crate::a::preemption_gate::PreemptionGate;
use crate::b::query_guard::QueryGuard;
use crate::f::score_range::a::task_class::TaskClass;
use std::mem::drop;

#[test]
fn gate_counts_guards() {
    let g = PreemptionGate::new();
    assert!(!g.should_preempt(TaskClass::Indexing));
    let a = g.enter_query();
    let b = g.enter_query();
    assert_eq!(g.waiting_queries(), 2);
    assert!(g.should_preempt(TaskClass::Indexing));
    assert!(!g.should_preempt(TaskClass::Query));
    drop(a);
    assert!(g.should_preempt(TaskClass::Indexing));
    drop(b);
    assert_eq!(g.waiting_queries(), 0);
}
