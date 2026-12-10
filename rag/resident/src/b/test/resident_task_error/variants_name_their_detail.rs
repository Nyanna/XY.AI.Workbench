use crate::a::device_kind::DeviceKind;
use crate::a::operation_kind::OperationKind;
use crate::b::resident_task_error::ResidentTaskError;
use std::convert::Into;
use std::string::ToString;

#[test]
fn variants_name_their_detail() {
    let cases = [
        (ResidentTaskError::Plan("zero top_k".into()), ["planning", "zero top_k"]),
        (
            ResidentTaskError::Op {
                kind: OperationKind::Embedding,
                device: DeviceKind::Gpu,
                reason: "oom".into(),
            },
            ["Embedding on Gpu", "oom"],
        ),
        (ResidentTaskError::Contract("rows".into()), ["contract", "rows"]),
        (ResidentTaskError::Index("missing".into()), ["index", "missing"]),
        (ResidentTaskError::Cancelled, ["cancelled", "task"]),
    ];
    for (error, parts) in cases {
        let text = error.to_string();
        for part in parts {
            assert!(text.contains(part), "{text}");
        }
    }
}
