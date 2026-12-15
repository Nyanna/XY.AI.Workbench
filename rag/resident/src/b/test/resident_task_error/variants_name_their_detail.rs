use crate::a::device_kind::DeviceKind;
use crate::a::operation_kind::OperationKind;
use crate::b::resident_task_error::ResidentTaskError;
use std::convert::Into;
use std::string::ToString;
use crate::a::device_kind::DeviceKind::GpuKind;
use crate::a::operation_kind::OperationKind::Embedding;
use crate::b::resident_task_error::ResidentTaskError::Cancelled;
use crate::b::resident_task_error::ResidentTaskError::Contract;
use crate::b::resident_task_error::ResidentTaskError::Index;
use crate::b::resident_task_error::ResidentTaskError::Op;
use crate::b::resident_task_error::ResidentTaskError::Plan;

#[test]
fn variants_name_their_detail() {
    let cases = [
        (Plan("zero top_k".into()), ["planning", "zero top_k"]),
        (
            Op {
                kind: Embedding,
                device: GpuKind,
                reason: "oom".into(),
            },
            ["Embedding on Gpu", "oom"],
        ),
        (Contract("rows".into()), ["contract", "rows"]),
        (Index("missing".into()), ["index", "missing"]),
        (Cancelled, ["cancelled", "task"]),
    ];
    for (error, parts) in cases {
        let text = error.to_string();
        for part in parts {
            assert!(text.contains(part), "{text}");
        }
    }
}
