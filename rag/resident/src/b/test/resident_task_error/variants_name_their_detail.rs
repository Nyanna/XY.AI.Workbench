use crate::a::device_kind::DeviceKind;
use crate::a::operation_kind::OperationKind;
use crate::b::resident_task_error::ResidentTaskError;
use std::convert::Into;
use std::string::ToString;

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
