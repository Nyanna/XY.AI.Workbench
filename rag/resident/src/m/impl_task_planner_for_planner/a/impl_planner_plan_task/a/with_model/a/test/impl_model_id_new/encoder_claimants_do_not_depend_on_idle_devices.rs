use crate::a::device_kind::DeviceKind;
use crate::a::embedding_mode::EmbeddingMode;
use crate::a::execution_environment::ExecutionEnvironment;
use crate::b::idle_notification::IdleNotification;
use crate::a::operation_kind::OperationKind;
use crate::h::planned_operation::PlannedOperation;
use crate::e::resource_requirements::ResourceRequirements;
use crate::g::task_spec::TaskSpec;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::embedding::embedding;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::idle_expander::idleExpander;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::run_embedding::run_embedding;
use std::option::Option::None;
use std::option::Option::Some;
use crate::a::device_kind::DeviceKind::CpuKind;
use crate::a::device_kind::DeviceKind::GpuKind;
use crate::a::embedding_mode::EmbeddingMode::Query;
use crate::a::execution_environment::ExecutionEnvironment::Any;
use crate::a::execution_environment::ExecutionEnvironment::CpuOnly;
use crate::a::operation_kind::OperationKind::Embedding;
use crate::a::operation_kind::OperationKind::IndexWrite;
use crate::a::operation_kind::OperationKind::L2Normalization;
use crate::a::operation_kind::OperationKind::Pooling;
use crate::a::operation_kind::OperationKind::Tokenization;

#[test]
fn encoder_claimants_do_not_depend_on_idle_devices() {
    let spec = embedding(Query, Some("idx"));
    let cases = [
        None,
        Some(idleExpander(&[])),
        Some(idleExpander(&[GpuKind])),
        Some(idleExpander(&[CpuKind])),
        Some(idleExpander(&[CpuKind, GpuKind])),
    ];
    for notification in cases {
        let ops = run_embedding(&spec, notification.as_ref());
        for op in &ops {
            let expected = match op.kind() {
                Embedding
                | Pooling
                | L2Normalization
                | IndexWrite => Any,
                Tokenization => CpuOnly,
                _ => unreachable!(),
            };
            assert_eq!(op.resource().environment(), expected);
        }
    }
}
