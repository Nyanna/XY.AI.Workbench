use crate::a::device_kind::DeviceKind;
use crate::a::embedding_mode::EmbeddingMode;
use crate::a::execution_environment::ExecutionEnvironment;
use crate::b::idle_notification::IdleNotification;
use crate::a::operation_kind::OperationKind;
use crate::h::planned_operation::PlannedOperation;
use crate::e::resource_requirements::ResourceRequirements;
use crate::g::task_spec::TaskSpec;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::embedding::embedding;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::idle_expander::idleExpander;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::run_embedding::run_embedding;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::vec::Vec;
#[test]
fn encoder_environment_follows_idle_devices() {
    let spec = embedding(EmbeddingMode::Query, Some("idx"));
    let cases: Vec<(Option<IdleNotification>, ExecutionEnvironment)> = vec![
        (None, ExecutionEnvironment::Any), (Some(idleExpander(& [])),
        ExecutionEnvironment::Any), (Some(idleExpander(& [DeviceKind::Gpu])),
        ExecutionEnvironment::GpuOnly), (Some(idleExpander(& [DeviceKind::Gpu,
        DeviceKind::Gpu])), ExecutionEnvironment::GpuOnly,), (Some(idleExpander(&
        [DeviceKind::Cpu])), ExecutionEnvironment::CpuOnly), (Some(idleExpander(&
        [DeviceKind::Cpu, DeviceKind::Gpu])), ExecutionEnvironment::Any,),
    ];
    for (notification, expected) in cases {
        let ops = run_embedding(&spec, notification.as_ref());
        for op in &ops {
            let env = op.resource().environment();
            match op.kind() {
                OperationKind::Embedding
                | OperationKind::Pooling
                | OperationKind::L2Normalization
                | OperationKind::IndexWrite => assert_eq!(env, expected),
                OperationKind::Tokenization => {
                    assert_eq!(env, ExecutionEnvironment::CpuOnly)
                }
                OperationKind::IndexWrite => assert_eq!(env, ExecutionEnvironment::Any),
                _ => unreachable!(),
            }
        }
    }
}
